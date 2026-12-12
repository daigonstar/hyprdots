//! What an AUR update will build, for reading before Update now (which builds without asking). paru keeps a git clone
//! of each AUR package it built, at the version you have; fetching it shows what changed in the build files since.
//! For a -git package the build files rarely change, so makepkg's mirror of its source, in the same folder, shows the
//! upstream commits it will build. Never built here with paru: the whole PKGBUILD, from paru -Gp.
//! Fetching only moves the remote refs (paru and makepkg fetch the same way when they update): nothing is checked out.

use regex::Regex;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";
/// The most upstream commits listed for a -git package
const MAX_COMMITS: usize = 40;

fn clone_dir() -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME").filter(|c| !c.is_empty()).map(PathBuf::from);
    cache.unwrap_or_else(|| crate::app::home().join(".cache")).join("paru/clone")
}

/// Everything to show for one AUR update, as terminal text
pub fn build_files(name: &str, old: &str, new: &str) -> String {
    let mut out = format!("{BOLD}==> {name}{RESET}  {DIM}{old} → {new}{RESET}\n\n");
    let dir = clone_dir().join(name);
    if !dir.join(".git").exists() {
        out += "paru has not built this one here before, so this is its whole PKGBUILD:\n\n";
        match run(Command::new("paru").args(["-Gp", name])) {
            Ok(text) if !text.trim().is_empty() => out += &text,
            Ok(_) => out += "paru found no PKGBUILD for it.\n",
            Err(e) => out += &format!("Could not get it: {e}\n"),
        }
        return out;
    }
    if let Err(e) = git(&dir, &["fetch", "--quiet", "origin"]) {
        out += &format!("{DIM}Could not reach the AUR ({e}): this is what was fetched before.{RESET}\n\n");
    }
    let upstream = git(&dir, &["rev-parse", "--abbrev-ref", "@{u}"])
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "origin/master".into());
    let range = format!("HEAD..{upstream}");
    let log = git(&dir, &["log", "--oneline", "--no-decorate", &range]).unwrap_or_default();
    if log.trim().is_empty() {
        out += "Its build files have not changed since the version you have.\n";
    } else {
        out += &format!("{BOLD}Its build files changed since the version you have:{RESET}\n");
        for line in log.lines() {
            out += &format!("  {line}\n");
        }
        out += "\n";
        // .SRCINFO only repeats the PKGBUILD
        out += &git(&dir, &["diff", "--color=always", "HEAD", &upstream, "--", ".", ":!.SRCINFO"]).unwrap_or_default();
    }
    if let Some(commits) = upstream_commits(&dir, old) {
        out += &format!("\n{BOLD}New upstream commits it will build:{RESET}\n");
        if commits.trim().is_empty() {
            out += "  none since the one you have\n";
        }
        for line in commits.lines().take(MAX_COMMITS) {
            out += &format!("  {line}\n");
        }
        if commits.lines().count() > MAX_COMMITS {
            out += &format!("  {DIM}…and more{RESET}\n");
        }
    }
    out
}

/// A -git package's new commits: its version names the commit it was built from (r5666.d1144f04,
/// 1.0.2.r1.g9144653), and makepkg's mirror of the source, fetched, has what is newer
fn upstream_commits(dir: &Path, old: &str) -> Option<String> {
    let built = commit_of(old)?;
    let mirror = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_dir() && p.join("HEAD").is_file() && p.join("objects").is_dir())?;
    let _ = git(&mirror, &["fetch", "--quiet"]);
    git(&mirror, &["log", "--oneline", "--no-decorate", &format!("{built}..HEAD")]).ok()
}

static COMMIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:\.g?|\+g)([0-9a-f]{7,40})(?:-\d+)?$").unwrap());

/// The commit hash in a VCS package's version, if there is one
pub fn commit_of(version: &str) -> Option<String> {
    let version = version.split_once(':').map_or(version, |(_, v)| v);
    COMMIT.captures(version).map(|m| m[1].to_string())
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    run(Command::new("git").arg("-C").arg(dir).args(args))
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd
        .env_remove("LD_PRELOAD")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("failed").trim().to_string())
    }
}

/// Text for VTE's feed, which takes it raw: a line end has to return to the start of the line too
pub fn for_terminal(text: &str) -> Vec<u8> {
    text.replace("\r\n", "\n").replace('\n', "\r\n").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commits_from_versions() {
        assert_eq!(commit_of("r5666.d1144f04-1").as_deref(), Some("d1144f04"));
        assert_eq!(commit_of("1.0.2.r1.g9144653-1").as_deref(), Some("9144653"));
        assert_eq!(commit_of("1:20260801.r27.g626182c-1").as_deref(), Some("626182c"));
        assert_eq!(commit_of("0.20.9-1"), None);
        assert_eq!(commit_of("20260801-1"), None, "a date is not a commit");
    }

    #[test]
    fn line_ends_for_the_terminal() {
        assert_eq!(for_terminal("a\nb\r\nc"), b"a\r\nb\r\nc");
    }

    #[test]
    fn a_real_clone() {
        // a paru-like clone of a package at its old version, and the AUR's newer commit
        let root = std::env::temp_dir().join(format!("review-test-{}", std::process::id()));
        let aur = root.join("aur.git");
        let dir = root.join("cache/paru/clone/demo-bin");
        let sh = |cmd: &str| {
            let ok = Command::new("bash").args(["-c", cmd]).env("GIT_CONFIG_GLOBAL", "/dev/null").output().unwrap();
            assert!(ok.status.success(), "{cmd}: {}", String::from_utf8_lossy(&ok.stderr));
        };
        let _ = std::fs::remove_dir_all(&root);
        let id = "-c user.name=t -c user.email=t@t -c init.defaultBranch=master";
        sh(&format!(
            "git init -q --bare {a} && git {id} clone -q {a} {d} 2>/dev/null; cd {d} && echo 'pkgver=1.0' > PKGBUILD && \
             git {id} add PKGBUILD && git {id} commit -qm 'Update to 1.0' && git push -q origin master && \
             git clone -q {a} {r}/up && cd {r}/up && echo 'pkgver=1.1' > PKGBUILD && \
             git {id} commit -qam 'Update to 1.1' && git push -q origin master",
            a = aur.display(),
            d = dir.display(),
            r = root.display()
        ));
        // SAFETY: tests in this module are the only ones that read XDG_CACHE_HOME
        unsafe { std::env::set_var("XDG_CACHE_HOME", root.join("cache")) };
        let text = build_files("demo-bin", "1.0-1", "1.1-1");
        assert!(text.contains("changed since the version you have"), "{text}");
        assert!(text.contains("Update to 1.1"), "{text}");
        assert!(text.contains("pkgver=1.1"), "{text}");
        assert!(!text.contains("Update to 1.0\n"), "only what is new: {text}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
