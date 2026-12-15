//! Putting text (or a picture) into the window you were in, once our window has closed. Shared by the emoji picker and
//! the clipboard window.
//!
//! Everything goes on the clipboard first. Then it is pasted with Ctrl+V sent by Hyprland, which is what reaches
//! Electron apps (they ignore what wtype types), or typed with wtype in a terminal, where Ctrl+V is not paste.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

/// What a launcher script gave our own window (the layer-shell preload) must not reach what we start.
pub fn command(program: &str) -> Command {
    let mut c = Command::new(program);
    c.env_remove("LD_PRELOAD");
    c
}

/// Put `bytes` on the clipboard, as `mime` when given (wl-copy guesses otherwise). wl-copy stays behind to serve it, so
/// it lasts after we exit.
pub fn copy(bytes: &[u8], mime: Option<&str>) -> bool {
    let mut c = command("wl-copy");
    if let Some(m) = mime {
        c.args(["--type", m]);
    }
    let Ok(mut child) = c.stdin(Stdio::piped()).stdout(Stdio::null()).spawn() else { return false };
    let wrote = child.stdin.take().is_some_and(|mut s| s.write_all(bytes).is_ok());
    wrote && child.wait().is_ok_and(|s| s.success())
}

/// Put it into the focused window. `copied` says it is on the clipboard (see `copy`), so it can be pasted. `text` is
/// typed with wtype where pasting does not work (terminals, or when it could not be copied), and is None for a
/// picture, which can only be pasted. True when it got there.
pub fn into_window(text: Option<&str>, copied: bool) -> bool {
    // The window you were in gets the keyboard back once ours has gone
    std::thread::sleep(Duration::from_millis(120));
    let terminal = active_class().is_some_and(|c| is_terminal(&c));
    if copied && !terminal && send_paste() {
        return true;
    }
    match text {
        Some(t) => command("wtype").arg("--").arg(t).status().is_ok_and(|s| s.success()),
        None => copied && terminal && send_terminal_paste(),
    }
}

/// A notification, for when something could not be put where it was asked to go.
pub fn notify(app: &str, title: &str, body: &str) {
    let _ = command("notify-send").args(["-a", app, "-t", "2500", "--", title, body]).status();
}

/// The class of the focused window, from Hyprland.
pub fn active_class() -> Option<String> {
    let out = command("hyprctl").args(["activewindow", "-j"]).output().ok()?;
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    json.get("class")?.as_str().map(str::to_string)
}

fn dispatch(call: &str) -> bool {
    // hyprctl exits 0 even when the call fails, so its output is what tells
    command("hyprctl")
        .args(["dispatch", call])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "ok")
}

/// Ctrl+V to the focused window, as a real key press from Hyprland.
pub fn send_paste() -> bool {
    dispatch(r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "V" })"#)
}

/// Ctrl+Shift+V, which is paste in a terminal.
fn send_terminal_paste() -> bool {
    dispatch(r#"hl.dsp.send_shortcut({ mods = "CTRL SHIFT", key = "V" })"#)
}

/// Terminals paste with Ctrl+Shift+V, and some send Ctrl+V on to the program inside, so they get typed into instead.
pub fn is_terminal(class: &str) -> bool {
    let class = class.to_lowercase();
    [
        "ghostty",
        "kitty",
        "foot",
        "alacritty",
        "wezterm",
        "konsole",
        "terminal",
        "xterm",
        "console",
        "terminator",
        "tilix",
    ]
    .iter()
    .any(|t| class.contains(t))
}

#[cfg(test)]
mod tests {
    #[test]
    fn terminals() {
        for class in ["com.mitchellh.ghostty", "kitty", "footclient", "Alacritty", "org.wezfurlong.wezterm", "xterm"] {
            assert!(super::is_terminal(class), "{class}");
        }
        for class in ["com.anthropic.Claude", "firefox", "org.gnome.TextEditor", "code", ""] {
            assert!(!super::is_terminal(class), "{class}");
        }
    }
}
