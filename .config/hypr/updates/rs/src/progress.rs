//! Reads what the update prints, as it goes to the terminal, and turns it into a progress bar: how far along it is, a
//! line on what it is doing, and whether it is waiting for an answer (a password, a [Y/n]) in the terminal.
//!
//! The update script marks where each part starts and ends with an escape sequence of our own (`ESC ] 7777 ; … BEL`),
//! which terminals ignore. Inside a part the progress comes from pacman's, makepkg's and flatpak's own output.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Dots,
    Repo,
    Aur,
    Flatpak,
}

impl Stage {
    fn parse(name: &str) -> Option<Stage> {
        match name {
            "dots" => Some(Stage::Dots),
            "repo" => Some(Stage::Repo),
            "aur" => Some(Stage::Aur),
            "flatpak" => Some(Stage::Flatpak),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Stage::Dots => "dots",
            Stage::Repo => "repo",
            Stage::Aur => "aur",
            Stage::Flatpak => "flatpak",
        }
    }
}

/// How many updates each part has, which sets its share of the bar. AUR packages are built, so each counts for more.
#[derive(Clone, Copy, Default, Debug)]
pub struct Plan {
    /// New hyprdots commits: update.sh runs first when there are any
    pub dots: usize,
    pub repo: usize,
    pub aur: usize,
    pub flatpak: usize,
}

impl Plan {
    /// From what the check found. The official part also runs when its check failed (there may be updates it could not
    /// see) and before AUR updates (they are built against the system, which has to be up to date first). Flatpak apps
    /// alone do not need it, or a password. The hyprdots part is set by the caller.
    pub fn new(official: usize, official_failed: bool, aur: usize, flatpak: usize) -> Plan {
        let repo = if official > 0 || official_failed || aur > 0 { official.max(1) } else { 0 };
        Plan { dots: 0, repo, aur, flatpak }
    }

    pub fn stages(&self) -> Vec<Stage> {
        let mut s = Vec::new();
        if self.dots > 0 {
            s.push(Stage::Dots);
        }
        if self.repo > 0 {
            s.push(Stage::Repo);
        }
        if self.aur > 0 {
            s.push(Stage::Aur);
        }
        if self.flatpak > 0 {
            s.push(Stage::Flatpak);
        }
        s
    }

    fn weight(&self, stage: Stage) -> f64 {
        match stage {
            // a git move and maybe a Rust rebuild or two, whatever the number of commits
            Stage::Dots => 3.0,
            Stage::Repo => self.repo.max(1) as f64,
            Stage::Aur => 4.0 * self.aur.max(1) as f64,
            Stage::Flatpak => 1.5 * self.flatpak.max(1) as f64,
        }
    }
}

/// The update, as a bash script for the terminal. Hyprdots goes first, with update.sh (the hyprupdate alias): it can
/// add packages the desktop now needs, and the package updates below then run on the new version. Branch main is only
/// the fallback, as in check::dots_repo: update.sh follows the saved .update-branch when there is one, and passing a
/// branch keeps it from asking which to follow. Nothing after it asks a question: pacman and paru take the default
/// answer to each (--noconfirm; a conflict's default is No, so it stops rather than guesses), paru skips reviewing the
/// build files, and flatpak says yes. The password comes from the window (askpass.rs). AUR packages are skipped if the
/// official part failed: building against a half-updated system goes wrong. Flatpak apps update either way.
pub fn script(plan: &Plan) -> String {
    let mut s = String::from(
        "mark() { printf '\\033]7777;%s\\007' \"$1\"; }\n\
         title() { printf '\\033[1m==> %s\\033[0m\\n' \"$1\"; }\n\
         failed=0\n",
    );
    let part = |stage: Stage, title: &str, command: &str| {
        let name = stage.name();
        format!(
            "mark stage={name}; title '{title}'\n{command}\nrc=$?\nmark done={name}:$rc; echo\n\
             rc_{name}=$rc; [ $rc -ne 0 ] && failed=$rc\n"
        )
    };
    if plan.dots > 0 {
        s += &part(
            Stage::Dots,
            "Hyprdots",
            "bash \"$(readlink -f \"$HOME/.config/hypr\")/../../update.sh\" origin main",
        );
    }
    if plan.repo > 0 {
        s += &part(Stage::Repo, "Official packages", "sudo pacman -Syu --noconfirm");
    }
    if plan.aur > 0 {
        s += &part(
            Stage::Aur,
            "AUR packages",
            "if [ \"${rc_repo:-0}\" -eq 0 ]; then paru -Sua --noconfirm --skipreview --sudoloop; else echo 'Skipped: the official packages did not finish'; false; fi",
        );
    }
    if plan.flatpak > 0 {
        s += &part(Stage::Flatpak, "Flatpak apps", "flatpak update -y");
    }
    s += "echo; [ $failed -eq 0 ] && title 'All done' || title 'Finished with errors'\nexit $failed\n";
    s
}

static MARKER: LazyLock<Regex> = LazyLock::new(|| Regex::new("\x1b\\]7777;([^\x07\x1b]*)\x07").unwrap());
static ESCAPES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("\x1b\\[[0-?]*[ -/]*[@-~]|\x1b\\][^\x07\x1b]*(?:\x07|\x1b\\\\)|\x1b[@-Z\\\\-_]|[\x00-\x08\x0b-\x1f\x7f]")
        .unwrap()
});
static TOTAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*Total\s*\(\s*(\d+)/\s*(\d+)\)").unwrap());
static STEP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\(\s*(\d+)/\s*(\d+)\)\s+(upgrading|installing|reinstalling|downgrading|removing)\s+(\S+)").unwrap()
});
static CHECKING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\(\s*\d+/\s*\d+\)\s+(checking|loading)\b").unwrap());
static BUILDING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Building (?:the )?(.+?) \(Rust\)").unwrap());
static MAKING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^==> Making package: (\S+)").unwrap());
static SOURCES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^==> (Retrieving sources|Starting (prepare|pkgver|build)\(\))").unwrap());
static FLATPAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(Updating|Installing)\s+(\d+)/(\d+)(?:[^\d%]*(\d+)%)?").unwrap());
/// What a program prints when it stops for an answer: sudo's password, pacman's and paru's questions, a pager
static PROMPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(password[^:]*:\s*$|\[[yn]/[yn]\]\s*$|\(default=\d+\):?\s*$|==>\s*$|enter a (number|selection)[^:]*:\s*$|^:\s*$|\(END\)\s*$)")
        .unwrap()
});

pub struct Tracker {
    plan: Plan,
    stage: Option<Stage>,
    /// Each part that has finished, with its exit code
    pub finished: Vec<(Stage, i32)>,
    /// How far into the current part, 0 to 1
    part: f64,
    status: String,
    /// What has come since the last line ended
    tail: Vec<u8>,
    waiting: bool,
    /// sudo said a password was wrong, since this was last asked
    wrong_password: bool,
    aur_built: usize,
    aur_installed: usize,
    /// The AUR packages being updated, to tell them from build dependencies paru installs on the way
    aur_names: Vec<String>,
    /// The package makepkg is on
    building: String,
    /// Packages pacman upgraded or installed, in order
    pub changed: Vec<String>,
}

impl Tracker {
    pub fn new(plan: Plan) -> Tracker {
        Tracker {
            plan,
            stage: None,
            finished: Vec::new(),
            part: 0.0,
            status: "Starting".into(),
            tail: Vec::new(),
            waiting: false,
            wrong_password: false,
            aur_built: 0,
            aur_installed: 0,
            aur_names: Vec::new(),
            building: String::new(),
            changed: Vec::new(),
        }
    }

    /// The names of the AUR updates (paru -Qua), so only they move the AUR part of the bar when they are installed
    pub fn with_aur_names(mut self, names: Vec<String>) -> Tracker {
        self.aur_names = names;
        self
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if b == b'\n' || b == b'\r' {
                let line = std::mem::take(&mut self.tail);
                if !line.is_empty() {
                    self.line(&String::from_utf8_lossy(&line));
                }
            } else {
                self.tail.push(b);
            }
        }
        // A question is printed without a line end, and waits
        let tail = clean(&String::from_utf8_lossy(&self.tail));
        self.waiting = !tail.trim().is_empty() && PROMPT.is_match(&tail);
    }

    /// 0 to 1 over the whole update
    pub fn fraction(&self) -> f64 {
        let stages = self.plan.stages();
        let total: f64 = stages.iter().map(|s| self.plan.weight(*s)).sum();
        if total == 0.0 {
            return 0.0;
        }
        let done: f64 = self.finished.iter().map(|(s, _)| self.plan.weight(*s)).sum();
        let current = match self.stage {
            Some(s) if !self.finished.iter().any(|(f, _)| *f == s) => self.plan.weight(s) * self.part,
            _ => 0.0,
        };
        ((done + current) / total).clamp(0.0, 1.0)
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    /// Stopped at a question that needs typing in the terminal
    pub fn waiting(&self) -> bool {
        self.waiting
    }

    /// Whether sudo turned a password down since the last time this was asked
    pub fn take_wrong_password(&mut self) -> bool {
        std::mem::take(&mut self.wrong_password)
    }

    pub fn failed(&self) -> Option<(Stage, i32)> {
        self.finished.iter().copied().find(|(_, code)| *code != 0)
    }

    fn line(&mut self, raw: &str) {
        for m in MARKER.captures_iter(raw) {
            self.marker(&m[1]);
        }
        let line = clean(raw);
        let text = line.trim_end();
        if text.trim().is_empty() {
            return;
        }
        if text.contains("Sorry, try again") {
            self.wrong_password = true;
        }
        match self.stage {
            Some(Stage::Dots) => self.dots_line(text),
            Some(Stage::Repo) => self.repo_line(text),
            Some(Stage::Aur) => self.aur_line(text),
            Some(Stage::Flatpak) => self.flatpak_line(text),
            None => {}
        }
    }

    fn marker(&mut self, text: &str) {
        if let Some(name) = text.strip_prefix("stage=") {
            if let Some(stage) = Stage::parse(name) {
                self.stage = Some(stage);
                self.part = 0.0;
                self.status = match stage {
                    Stage::Dots => "Updating hyprdots",
                    Stage::Repo => "Updating official packages",
                    Stage::Aur => "Updating AUR packages",
                    Stage::Flatpak => "Updating Flatpak apps",
                }
                .into();
            }
        } else if let Some(rest) = text.strip_prefix("done=") {
            let (name, code) = rest.split_once(':').unwrap_or((rest, "0"));
            if let Some(stage) = Stage::parse(name) {
                self.finished.push((stage, code.trim().parse().unwrap_or(1)));
                self.part = 1.0;
            }
        }
    }

    /// update.sh: fetch, move to the new version, then new packages and the Rust apps it rebuilds
    fn dots_line(&mut self, text: &str) {
        if text.starts_with("Fetching from") {
            self.set(0.05, "Fetching hyprdots");
        } else if text.starts_with("Moving to") {
            self.set(0.15, "Moving to the new hyprdots");
        } else if text.starts_with("Update complete.") {
            self.set(0.3, "Hyprdots updated, finishing up");
        } else if text.starts_with("Installing new required packages") {
            self.set(self.part.max(0.35), "Installing packages hyprdots now needs");
        } else if let Some(m) = BUILDING.captures(text) {
            let what = m[1].to_string();
            self.set((self.part + 0.15).min(0.9), &format!("Rebuilding {what}"));
        }
    }

    /// pacman: sync, download (its Total line), checks, then one (i/m) line per package, then hooks
    fn repo_line(&mut self, text: &str) {
        if text.contains("Synchronizing package databases") {
            self.set(0.02, "Syncing package databases");
        } else if text.contains("Starting full system upgrade") {
            self.set(0.04, "Looking for upgrades");
        } else if let Some(m) = TOTAL.captures(text) {
            let (i, n) = (num(&m[1]), num(&m[2]));
            self.set(0.05 + 0.45 * ratio(i, n), &format!("Downloading {i} of {n}"));
        } else if CHECKING.is_match(text) {
            self.set(self.part.max(0.5), "Checking packages");
        } else if let Some(m) = STEP.captures(text) {
            self.step(&m, 0.55, 0.43);
        } else if text.contains("Running post-transaction hooks") {
            self.set(0.98, "Finishing up");
        } else if text.contains("there is nothing to do") {
            self.set(1.0, "Nothing to do");
        }
    }

    /// paru: fetch the PKGBUILDs, then for each package makepkg builds it and pacman installs it, with any build
    /// dependencies installed on the way. Each package is 85% building and 15% installing of its share.
    fn aur_line(&mut self, text: &str) {
        let n = self.plan.aur.max(1);
        let k = (self.aur_built + 1).min(n);
        if let Some(m) = MAKING.captures(text) {
            self.building = m[1].to_string();
            let status = format!("Building {} ({k} of {n})", self.building);
            self.set(self.aur_part(), &status);
        } else if let Some(m) = SOURCES.captures(text) {
            let status = if m[1].starts_with("Retrieving") {
                format!("Fetching sources for {} ({k} of {n})", self.building)
            } else {
                format!("Building {} ({k} of {n})", self.building)
            };
            self.set(self.aur_part(), &status);
        } else if text.starts_with("==> Finished making:") {
            self.aur_built += 1;
            self.part = self.part.max(self.aur_part());
        } else if let Some(m) = STEP.captures(text) {
            let name = m[4].to_string();
            let ours = self.aur_names.is_empty() || self.aur_names.contains(&name);
            if ours && &m[3] != "removing" {
                self.aur_installed += 1;
                if !self.changed.contains(&name) {
                    self.changed.push(name.clone());
                }
                self.set(self.aur_part(), &format!("Installing {name}"));
            } else {
                self.set(self.part, &format!("Installing {name} (needed to build)"));
            }
        } else if text.contains("Downloading PKGBUILDs") {
            self.set(self.part, "Fetching AUR packages");
        } else if text.contains("there is nothing to do") {
            self.set(1.0, "Nothing to do");
        }
    }

    fn aur_part(&self) -> f64 {
        let n = self.plan.aur.max(1);
        (0.85 * self.aur_built.min(n) as f64 + 0.15 * self.aur_installed.min(n) as f64) / n as f64
    }

    fn flatpak_line(&mut self, text: &str) {
        if let Some(m) = FLATPAK.captures(text) {
            let (i, n) = (num(&m[2]), num(&m[3]));
            let pct = m.get(4).map_or(0, |p| num(p.as_str())).min(100);
            let done = i.saturating_sub(1) as f64 + pct as f64 / 100.0;
            self.set(done / n.max(1) as f64, &format!("Updating app {i} of {n}"));
        } else if text.contains("Nothing to do") || text.contains("Changes complete") {
            self.set(1.0, "Apps updated");
        }
    }

    /// `(i/m) upgrading name`: base + span × i/m of the current part
    fn step(&mut self, m: &regex::Captures, base: f64, span: f64) {
        let (i, n) = (num(&m[1]), num(&m[2]));
        let name = m[4].to_string();
        let verb = match &m[3] {
            "removing" => "Removing",
            "installing" => "Installing",
            _ => "Upgrading",
        };
        if &m[3] != "removing" && !self.changed.contains(&name) {
            self.changed.push(name.clone());
        }
        self.set(base + span * ratio(i, n), &format!("{verb} {name} ({i} of {n})"));
    }

    /// The bar only moves forward within a part: a later line that reads as less done (a dependency installed part way)
    /// does not take it back
    fn set(&mut self, part: f64, status: &str) {
        self.part = self.part.max(part.clamp(0.0, 1.0));
        self.status = status.to_string();
    }
}

fn clean(text: &str) -> String {
    ESCAPES.replace_all(text, "").into_owned()
}

fn num(s: &str) -> usize {
    s.parse().unwrap_or(0)
}

fn ratio(i: usize, n: usize) -> f64 {
    if n == 0 { 0.0 } else { (i as f64 / n as f64).min(1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        Plan { dots: 0, repo: 4, aur: 1, flatpak: 2 }
    }

    #[test]
    fn a_repo_upgrade_moves_the_bar() {
        let mut t = Tracker::new(plan());
        t.feed(b"\x1b]7777;stage=repo\x07\x1b[1m==> Official packages\x1b[0m\n:: Synchronizing package databases...\n");
        assert_eq!(t.status(), "Syncing package databases");
        // pacman redraws its Total line with carriage returns
        t.feed(b" Total ( 1/4)   10 MiB\r Total ( 4/4)   40 MiB\n");
        assert_eq!(t.status(), "Downloading 4 of 4");
        t.feed(b"(1/4) checking keys in keyring\n(3/4) upgrading linux-surface    [####] 100%\n");
        assert_eq!(t.status(), "Upgrading linux-surface (3 of 4)");
        assert_eq!(t.changed, ["linux-surface"]);
        let repo_share = 4.0 / (4.0 + 4.0 + 3.0);
        assert!((t.fraction() - repo_share * (0.55 + 0.43 * 0.75)).abs() < 1e-9);
        t.feed(b"\x1b]7777;done=repo:0\x07");
        t.feed(b"\n");
        assert!((t.fraction() - repo_share).abs() < 1e-9);
        assert_eq!(t.failed(), None);
    }

    #[test]
    fn aur_builds_and_flatpak() {
        let mut t = Tracker::new(plan());
        t.feed(b"\x1b]7777;done=repo:0\x07\n\x1b]7777;stage=aur\x07\n==> Making package: paru-bin 2.0-1 (Sat)\n");
        assert_eq!(t.status(), "Building paru-bin (1 of 1)");
        t.feed(b"==> Finished making: paru-bin 2.0-1\n\x1b]7777;done=aur:0\x07\n\x1b]7777;stage=flatpak\x07\n");
        t.feed("Updating 2/2… ████▌     45%  1.2 MB/s\r".as_bytes());
        assert_eq!(t.status(), "Updating app 2 of 2");
        let before = (4.0 + 4.0) / 11.0;
        assert!((t.fraction() - (before + 3.0 / 11.0 * (1.45 / 2.0))).abs() < 1e-9);
        t.feed(b"\x1b]7777;done=flatpak:1\x07\n");
        assert_eq!(t.fraction(), 1.0);
        assert_eq!(t.failed(), Some((Stage::Flatpak, 1)));
    }

    #[test]
    fn questions_are_noticed_until_answered() {
        let mut t = Tracker::new(plan());
        t.feed(b"\x1b]7777;stage=repo\x07\n[sudo] password for robb: ");
        assert!(t.waiting());
        t.feed(b"\n");
        assert!(!t.waiting());
        t.feed(b"\x1b[1;34m::\x1b[0m Proceed with installation? [Y/n] ");
        assert!(t.waiting());
        t.feed(b"y\n(1/4) upgrading a\n");
        assert!(!t.waiting());
        // sudo's own word on a wrong password, read once
        assert!(!t.take_wrong_password());
        t.feed(b"Sorry, try again.\n");
        assert!(t.take_wrong_password());
        assert!(!t.take_wrong_password());
        // A progress line that is redrawn in place is not a question
        t.feed(b" a-1.0-1-x86_64   [####    ]  50%");
        assert!(!t.waiting());
    }

    #[test]
    fn aur_packages_are_built_and_installed_one_by_one() {
        // paru installs each package straight after building it, and build dependencies on the way
        let plan = Plan { dots: 0, repo: 0, aur: 2, flatpak: 1 };
        let mut t = Tracker::new(plan).with_aur_names(vec!["artcraft-launcher-bin".into(), "waybar-cava-git".into()]);
        let aur_share = 8.0 / 9.5;
        t.feed(b"\x1b]7777;stage=aur\x07\n:: Downloading PKGBUILDs...\n");
        assert_eq!(t.status(), "Fetching AUR packages");
        t.feed(b"(1/1) installing cava    [####] 100%\n");
        assert_eq!(t.status(), "Installing cava (needed to build)");
        assert_eq!(t.fraction(), 0.0);
        t.feed(
            b"==> Making package: artcraft-launcher-bin 0.20.9-1 (Wed)\n==> Finished making: artcraft-launcher-bin\n",
        );
        t.feed(b"(1/1) upgrading artcraft-launcher-bin   [####] 100%\n");
        assert!((t.fraction() - aur_share * 0.5).abs() < 1e-9, "{}", t.fraction());
        t.feed(b"==> Making package: waybar-cava-git r5670-1 (Wed)\n==> Retrieving sources...\n");
        assert_eq!(t.status(), "Fetching sources for waybar-cava-git (2 of 2)");
        t.feed(b"==> Starting build()...\n");
        assert_eq!(t.status(), "Building waybar-cava-git (2 of 2)");
        assert!((t.fraction() - aur_share * 0.5).abs() < 1e-9, "still half way while the second builds");
        t.feed(b"==> Finished making: waybar-cava-git\n(1/1) upgrading waybar-cava-git\n");
        assert!((t.fraction() - aur_share).abs() < 1e-9);
        assert_eq!(t.changed, ["artcraft-launcher-bin", "waybar-cava-git"]);
    }

    #[test]
    fn the_official_part_runs_when_it_could_not_be_checked_or_before_the_aur() {
        assert_eq!(Plan::new(0, true, 0, 1).stages(), [Stage::Repo, Stage::Flatpak]);
        assert_eq!(Plan::new(0, false, 2, 1).stages(), [Stage::Repo, Stage::Aur, Stage::Flatpak]);
        assert_eq!(Plan::new(0, false, 0, 1).stages(), [Stage::Flatpak], "no password for Flatpak alone");
        assert_eq!(Plan::new(5, false, 0, 0).repo, 5);
        assert!(Plan::new(0, false, 0, 0).stages().is_empty());
    }

    #[test]
    fn the_script_runs_and_marks_each_part() {
        let script = script(&Plan { dots: 0, repo: 0, aur: 2, flatpak: 1 });
        assert!(!script.contains("pacman -Syu"));
        assert!(script.contains("paru -Sua --noconfirm --skipreview --sudoloop"));
        assert!(script.contains("flatpak update -y"));
        // with the programs stubbed out, the markers come out in order and the tracker follows them
        let stubbed = format!(
            "paru() {{ echo '==> Making package: x 1-1'; echo '==> Finished making: x 1-1'; return 1; }}\n\
                               flatpak() {{ echo 'Changes complete.'; }}\n{script}"
        );
        let out = std::process::Command::new("bash").args(["-c", &stubbed]).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        let mut t = Tracker::new(Plan { dots: 0, repo: 0, aur: 2, flatpak: 1 });
        t.feed(&out.stdout);
        assert_eq!(t.finished, [(Stage::Aur, 1), (Stage::Flatpak, 0)]);
        assert_eq!(t.fraction(), 1.0);
    }

    #[test]
    fn hyprdots_goes_first_and_its_failure_does_not_skip_the_aur() {
        // a home whose ~/.config/hypr links into a repo, as the installer makes it; its update.sh fails
        let root = std::env::temp_dir().join(format!("hyprdots-updates-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("repo/.config/hypr")).unwrap();
        std::fs::create_dir_all(root.join("home/.config")).unwrap();
        std::os::unix::fs::symlink(root.join("repo/.config/hypr"), root.join("home/.config/hypr")).unwrap();
        std::fs::write(
            root.join("repo/update.sh"),
            "echo \"args $*\"; echo 'Fetching from origin...'; echo 'Moving to origin/main'; exit 3\n",
        )
        .unwrap();
        let plan = Plan { dots: 2, repo: 0, aur: 1, flatpak: 0 };
        let stubbed = format!("paru() {{ echo 'ran paru'; }}\n{}", script(&plan));
        let out =
            std::process::Command::new("bash").args(["-c", &stubbed]).env("HOME", root.join("home")).output().unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("args origin main"), "{text}");
        assert!(text.contains("ran paru"), "{text}");
        assert!(text.find("Moving to").unwrap() < text.find("ran paru").unwrap());
        assert_eq!(out.status.code(), Some(3));
        let mut t = Tracker::new(plan);
        t.feed(&out.stdout);
        assert_eq!(t.finished, [(Stage::Dots, 3), (Stage::Aur, 0)]);
        assert_eq!(t.failed(), Some((Stage::Dots, 3)));
    }

    #[test]
    fn hyprdots_progress() {
        let mut t = Tracker::new(Plan { dots: 5, repo: 1, aur: 0, flatpak: 0 });
        t.feed(b"\x1b]7777;stage=dots\x07\nFetching from origin...\n");
        assert_eq!(t.status(), "Fetching hyprdots");
        t.feed(b"Update complete. Local branch 'main' now matches 'origin/main'.\n");
        t.feed(b"Building the Updates window (Rust); the first build takes a few minutes...\n");
        assert_eq!(t.status(), "Rebuilding Updates window");
        assert!((t.fraction() - 3.0 / 4.0 * 0.45).abs() < 1e-9);
        t.feed(b"\x1b]7777;done=dots:0\x07\n");
        assert!((t.fraction() - 0.75).abs() < 1e-9);
    }

    #[test]
    fn only_planned_parts_count() {
        let mut t = Tracker::new(Plan { dots: 0, repo: 0, aur: 0, flatpak: 3 });
        t.feed(b"\x1b]7777;stage=flatpak\x07\nUpdating 1/3\n");
        assert_eq!(t.fraction(), 0.0);
        t.feed(b"\x1b]7777;done=flatpak:0\x07\n");
        assert_eq!(t.fraction(), 1.0);
        assert_eq!(Tracker::new(Plan::default()).fraction(), 0.0);
    }
}
