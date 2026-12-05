//! A scheduled update is a systemd user timer, hyprdots-update.timer, that opens this window at the chosen time with
//! `--start`, which installs the updates (asking for the password in its terminal). The window removes the timer when
//! it runs, so a schedule happens once. Persistent=true: if the PC was off at that time, it runs at the next login.
//! The units live in ~/.local/share/systemd/user, outside the hyprdots repo.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const UNIT: &str = "hyprdots-update";

fn dir() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()).map(PathBuf::from);
    data.unwrap_or_else(|| crate::app::home().join(".local/share")).join("systemd/user")
}

fn timer_path() -> PathBuf {
    dir().join(format!("{UNIT}.timer"))
}

/// The time a schedule is set for, `YYYY-MM-DD HH:MM`, if there is one
pub fn current() -> Option<String> {
    on_calendar(&fs::read_to_string(timer_path()).ok()?)
}

fn on_calendar(timer: &str) -> Option<String> {
    let value = timer.lines().find_map(|l| l.trim().strip_prefix("OnCalendar="))?.trim();
    // Written as YYYY-MM-DD HH:MM:00
    Some(value.strip_suffix(":00").unwrap_or(value).to_string())
}

pub fn timer_unit(when: &str) -> String {
    format!(
        "# Made by the Updates window (hyprdots); it removes this when the update runs.\n\
         [Unit]\nDescription=Hyprdots: install updates at the time picked in the Updates window\n\n\
         [Timer]\nOnCalendar={when}:00\nPersistent=true\nUnit={UNIT}.service\n\n\
         [Install]\nWantedBy=timers.target\n"
    )
}

pub fn service_unit(launcher: &str) -> String {
    format!(
        "# Made by the Updates window (hyprdots).\n\
         [Unit]\nDescription=Hyprdots: open the Updates window and install updates\n\n\
         [Service]\nType=simple\nExecStart={launcher} --start\n"
    )
}

/// Sets the update for `when` (`YYYY-MM-DD HH:MM`, local time), replacing any earlier schedule.
pub fn set(when: &str) -> Result<(), String> {
    let launcher = crate::app::home().join(".config/hypr/updates/updates.sh");
    fs::create_dir_all(dir()).map_err(|e| format!("could not make {}: {e}", dir().display()))?;
    fs::write(dir().join(format!("{UNIT}.service")), service_unit(&launcher.to_string_lossy()))
        .and_then(|_| fs::write(timer_path(), timer_unit(when)))
        .map_err(|e| format!("could not write the timer: {e}"))?;
    systemctl(&["daemon-reload"])?;
    // restart, so a changed time takes effect when the timer was already running
    systemctl(&["enable", &format!("{UNIT}.timer")])?;
    systemctl(&["restart", &format!("{UNIT}.timer")])
}

/// Removes the schedule. Leaves the service unit alone: it may be the one running this window.
pub fn clear() -> Result<(), String> {
    if !timer_path().exists() {
        return Ok(());
    }
    let _ = systemctl(&["disable", "--now", &format!("{UNIT}.timer")]);
    fs::remove_file(timer_path()).map_err(|e| format!("could not remove the timer: {e}"))?;
    systemctl(&["daemon-reload"])
}

fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .env_remove("LD_PRELOAD")
        .output()
        .map_err(|e| format!("could not run systemctl: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timer_round_trips() {
        let unit = timer_unit("2026-12-05 22:30");
        assert!(unit.contains("\nOnCalendar=2026-12-05 22:30:00\nPersistent=true\n"));
        assert_eq!(on_calendar(&unit).as_deref(), Some("2026-12-05 22:30"));
        assert_eq!(on_calendar("[Timer]\n"), None);
        assert!(
            service_unit("/home/x/.config/hypr/updates/updates.sh")
                .contains("ExecStart=/home/x/.config/hypr/updates/updates.sh --start\n")
        );
    }
}
