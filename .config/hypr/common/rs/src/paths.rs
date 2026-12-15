//! Where hyprdots keeps things, the same for every window.

use std::path::PathBuf;

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// XDG_CONFIG_HOME, or ~/.config
pub fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|c| !c.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
}

/// ~/.local/state/hyprdots, where windows remember things between runs
pub fn state() -> PathBuf {
    home().join(".local/state/hyprdots")
}

/// The Theme page's colours, as the quick tray reads them
pub fn theme_css() -> PathBuf {
    home().join(".config/hypr/tray/theme.css")
}

/// GTK 4's user stylesheet, where a theme override puts its look
pub fn gtk4_css() -> PathBuf {
    config().join("gtk-4.0/gtk.css")
}

/// Touch mode (bigger targets) is on while this file exists
pub fn touch_mode() -> bool {
    state().join("touch-mode").exists()
}
