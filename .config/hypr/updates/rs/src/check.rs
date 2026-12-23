//! What is waiting to be updated: official packages (checkupdates, which reads a copy of the databases and needs no
//! root), AUR packages (paru -Qua), Flatpak apps, and new commits to hyprdots itself (what update.sh brings in). The
//! same four sources as waybar/scripts/updates.sh.

use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Hyprdots,
    Official,
    Aur,
    Flatpak,
}

impl Source {
    pub const ALL: [Source; 4] = [Source::Hyprdots, Source::Official, Source::Aur, Source::Flatpak];

    pub fn title(self) -> &'static str {
        match self {
            Source::Hyprdots => "Hyprdots",
            Source::Official => "Official packages",
            Source::Aur => "AUR",
            Source::Flatpak => "Flatpak apps",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub source: Source,
    pub name: String,
    pub old: String,
    pub new: String,
}

impl Update {
    /// `old → new`, said plainly where the versions do not say it: a Flatpak rebuilt at the same version, and a -git
    /// package paru only knows has new commits
    pub fn version_label(&self) -> String {
        match (self.old.as_str(), self.new.as_str()) {
            ("", new) => new.to_string(),
            (old, "latest-commit") => format!("{old}  →  new commits"),
            (old, new) if old == new => format!("{old}  ·  new build"),
            (old, new) => format!("{old}  →  {new}"),
        }
    }

    /// Updated, it takes a restart to be in use (the same list as assistant/agent_monitor.py, plus the Surface kernel).
    pub fn needs_restart(&self) -> bool {
        matches!(self.source, Source::Official | Source::Aur) && is_core(&self.name)
    }
}

pub fn is_core(name: &str) -> bool {
    const CORE: [&str; 11] = [
        "linux",
        "linux-lts",
        "linux-zen",
        "linux-hardened",
        "linux-surface",
        "linux-firmware",
        "mesa",
        "systemd",
        "glibc",
        "hyprland",
        "nvidia",
    ];
    CORE.contains(&name) || name.starts_with("nvidia-") || name.starts_with("linux-firmware-")
}

#[derive(Default, Debug)]
pub struct Check {
    pub updates: Vec<Update>,
    /// One line per source that could not be read
    pub errors: Vec<String>,
    /// checkupdates failed, so there may be official updates that are not listed
    pub official_failed: bool,
}

impl Check {
    pub fn count(&self, source: Source) -> usize {
        self.updates.iter().filter(|u| u.source == source).count()
    }

    /// The line under the title. Only "Up to date" when every source answered: a failed one may have updates waiting.
    pub fn summary(&self) -> String {
        match (self.updates.len(), self.errors.is_empty()) {
            (0, true) => "Up to date".into(),
            (0, false) => "Could not check everything".into(),
            (1, true) => "1 update".into(),
            (n, true) => format!("{n} updates"),
            (1, false) => "1 update, could not check everything".into(),
            (n, false) => format!("{n} updates, could not check everything"),
        }
    }
}

/// The hyprdots checkout (~/.config/hypr is a link into it) and the branch update.sh follows: the saved
/// .update-branch, or main. None when it is not a git checkout.
pub fn dots_repo() -> Option<(PathBuf, String)> {
    let hypr = std::fs::canonicalize(crate::app::home().join(".config/hypr")).ok()?;
    let repo = hypr.parent()?.parent()?.to_path_buf();
    if !repo.join(".git").exists() {
        return None;
    }
    let branch = std::fs::read_to_string(repo.join(".update-branch")).unwrap_or_default().trim().to_string();
    Some((repo, if branch.is_empty() { "main".into() } else { branch }))
}

/// Runs the four checks. Blocks for as long as they take (checkupdates syncs a copy of the databases).
pub fn run() -> Check {
    let mut check = Check::default();
    if let Some((repo, branch)) = dots_repo() {
        let dir = repo.to_string_lossy().into_owned();
        // Only moves git's copy of the remote branch; offline, the last fetch is compared instead
        let fetched = output("git", &["-C", &dir, "fetch", "--quiet", "origin", &branch]);
        let range = format!("HEAD..refs/remotes/origin/{branch}");
        match output("git", &["-C", &dir, "log", "--format=%h%x09%s", &range]) {
            Ok((0, out)) => check.updates.extend(parse_commits(&out)),
            Ok((_, err)) => check.errors.push(format!("Hyprdots: {}", last_line(&err, "git log failed"))),
            Err(e) => check.errors.push(format!("Hyprdots: {e}")),
        }
        // Offline, the last fetch is still compared above; just say this one could not be checked
        match &fetched {
            Ok((0, _)) | Err(_) => {}
            Ok((_, err)) => check
                .errors
                .push(format!("Hyprdots: could not check for new changes ({})", last_line(err, "git fetch failed"))),
        }
    }
    // A database copy of our own: checkupdates gives up ("Cannot fetch updates") when another one, such as the bar's,
    // is syncing the shared copy in /tmp at the same moment. In the cache, so the next check only fetches what changed.
    let db = crate::app::cache_dir().join("checkup-db");
    let checkupdates = || output_env("checkupdates", &[], &[("CHECKUPDATES_DB", db.to_string_lossy().as_ref())]);
    let mut result = checkupdates();
    if matches!(result, Ok((code, _)) if code != 0 && code != 2) {
        // once more, for a mirror that did not answer in time
        std::thread::sleep(std::time::Duration::from_secs(2));
        result = checkupdates();
    }
    match result {
        Ok((0, out)) => check.updates.extend(parse_arrows(&out, Source::Official)),
        Ok((2, _)) => {}
        Ok((_, err)) => {
            check.official_failed = true;
            check.errors.push(format!("Official packages: {}", last_line(&err, "checkupdates failed")));
        }
        Err(e) => {
            check.official_failed = true;
            check.errors.push(format!("Official packages: {e} (needs pacman-contrib)"));
        }
    }
    if which("paru") {
        match output("paru", &["-Qua"]) {
            Ok((0, out)) => check.updates.extend(parse_arrows(&out, Source::Aur)),
            Ok((1, _)) => {} // nothing pending
            Ok((_, err)) => check.errors.push(format!("AUR: {}", last_line(&err, "paru -Qua failed"))),
            Err(e) => check.errors.push(format!("AUR: {e}")),
        }
    }
    if which("flatpak") {
        let updates = output("flatpak", &["remote-ls", "--updates", "--columns=name,application,version,branch"]);
        match updates {
            Ok((0, out)) => {
                let installed = output("flatpak", &["list", "--columns=application,version,branch"])
                    .map(|(_, o)| o)
                    .unwrap_or_default();
                check.updates.extend(parse_flatpak(&out, &installed));
            }
            Ok((_, err)) => check.errors.push(format!("Flatpak: {}", last_line(&err, "flatpak remote-ls failed"))),
            Err(e) => check.errors.push(format!("Flatpak: {e}")),
        }
    }
    check
}

/// `hash<TAB>subject` lines from git log, newest first: one entry per new hyprdots commit
pub fn parse_commits(text: &str) -> Vec<Update> {
    text.lines()
        .filter_map(|l| {
            let (hash, subject) = l.split_once('\t')?;
            let hash = hash.trim();
            (!hash.is_empty()).then(|| Update {
                source: Source::Hyprdots,
                name: subject.trim().into(),
                old: String::new(),
                new: hash.into(),
            })
        })
        .collect()
}

/// `name old -> new` lines, from checkupdates and paru -Qua (paru adds `[ignored]` to packages it will skip).
pub fn parse_arrows(text: &str, source: Source) -> Vec<Update> {
    text.lines()
        .filter(|l| !l.contains("[ignored]"))
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let (name, old, arrow, new) = (words.next()?, words.next()?, words.next()?, words.next()?);
            (arrow == "->").then(|| Update { source, name: name.into(), old: old.into(), new: new.into() })
        })
        .collect()
}

/// `flatpak remote-ls --updates` (name, application, version, branch) against `flatpak list` (application, version,
/// branch), tab separated. Runtimes often have no version, so the branch stands in.
pub fn parse_flatpak(updates: &str, installed: &str) -> Vec<Update> {
    let old_of = |app: &str| {
        installed.lines().map(|l| l.split('\t').collect::<Vec<_>>()).find(|c| c.first() == Some(&app)).map(|c| {
            let version = c.get(1).copied().unwrap_or("").trim();
            if version.is_empty() { c.get(2).copied().unwrap_or("").trim().to_string() } else { version.to_string() }
        })
    };
    updates
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').map(str::trim).collect();
            let app = *c.get(1).filter(|a| !a.is_empty())?;
            let name = c.first().filter(|n| !n.is_empty()).copied().unwrap_or(app);
            let version = c.get(2).copied().unwrap_or("");
            let new = if version.is_empty() { c.get(3).copied().unwrap_or("") } else { version };
            Some(Update {
                source: Source::Flatpak,
                name: name.into(),
                old: old_of(app).unwrap_or_default(),
                new: new.into(),
            })
        })
        .collect()
}

fn which(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Exit code and stdout, or stderr when it failed
fn output(program: &str, args: &[&str]) -> Result<(i32, String), String> {
    output_env(program, args, &[])
}

fn output_env(program: &str, args: &[&str], env: &[(&str, &str)]) -> Result<(i32, String), String> {
    let out = Command::new(program)
        .args(args)
        .envs(env.iter().copied())
        .env_remove("LD_PRELOAD")
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0") // git fetch must fail, not wait for a password nobody sees
        .output()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    let text = if code == 0 { &out.stdout } else { &out.stderr };
    Ok((code, String::from_utf8_lossy(text).into_owned()))
}

fn last_line(text: &str, fallback: &str) -> String {
    text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or(fallback).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows() {
        let got = parse_arrows(
            "linux 6.12.1-1 -> 6.12.2-1\nzen-browser-bin 1.0-1 -> 1.1-1 [ignored]\nbad line\n",
            Source::Aur,
        );
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].old.as_str(), got[0].new.as_str()), ("linux", "6.12.1-1", "6.12.2-1"));
        assert!(got[0].needs_restart());
    }

    #[test]
    fn flatpak_versions_and_branches() {
        let updates =
            "Firefox\torg.mozilla.firefox\t135.0\tstable\nMesa\torg.freedesktop.Platform.GL.default\t\t24.08\n";
        let installed = "org.mozilla.firefox\t134.0\tstable\norg.freedesktop.Platform.GL.default\t\t24.08\n";
        let got = parse_flatpak(updates, installed);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].name.as_str(), got[0].old.as_str(), got[0].new.as_str()), ("Firefox", "134.0", "135.0"));
        assert_eq!((got[1].old.as_str(), got[1].new.as_str()), ("24.08", "24.08"));
        assert!(!got[1].needs_restart(), "a Flatpak runtime called mesa is not the system's");
    }

    #[test]
    fn a_failed_check_is_not_up_to_date() {
        assert_eq!(Check::default().summary(), "Up to date");
        let failed = Check { errors: vec!["Official packages: failed".into()], ..Check::default() };
        assert_eq!(failed.summary(), "Could not check everything");
        let updates = parse_arrows("a 1 -> 2\nb 1 -> 2\n", Source::Aur);
        assert_eq!(Check { updates, ..failed }.summary(), "2 updates, could not check everything");
    }

    #[test]
    fn version_labels() {
        let u =
            |old: &str, new: &str| Update { source: Source::Aur, name: "x".into(), old: old.into(), new: new.into() };
        assert_eq!(u("1.0", "1.1").version_label(), "1.0  →  1.1");
        assert_eq!(u("3.2.8", "3.2.8").version_label(), "3.2.8  ·  new build");
        assert_eq!(u("r5666.d1144f04-1", "latest-commit").version_label(), "r5666.d1144f04-1  →  new commits");
        assert_eq!(u("", "24.08").version_label(), "24.08");
    }

    #[test]
    fn commits() {
        let got = parse_commits("022298c\tMerge pull request #30\ncb490aa\tlinux\n\nnot a commit\n");
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].name.as_str(), got[0].new.as_str()), ("Merge pull request #30", "022298c"));
        assert!(got.iter().all(|u| u.source == Source::Hyprdots && u.old.is_empty()));
        assert!(!got[1].needs_restart(), "a commit called linux is not the kernel");
    }

    #[test]
    fn core_packages() {
        for name in ["linux", "linux-surface", "nvidia-open", "linux-firmware-intel", "glibc"] {
            assert!(is_core(name), "{name}");
        }
        for name in ["linux-api-headers", "firefox", "mesa-utils"] {
            assert!(!is_core(name), "{name}");
        }
    }
}
