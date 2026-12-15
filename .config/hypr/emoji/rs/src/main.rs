//! Emoji picker (Super+.): search or browse, and the emoji you pick is copied and put into the window you were in.
//! Recent picks, favourites and a skin tone are remembered. Replaces rofimoji, which scripts/emoji.sh still falls back to.
//!
//!   hyprdots-emoji             the picker
//!   hyprdots-emoji --version   print the version (also shows the binary still links: the build script checks this)

mod app;
mod data;
mod search;
mod state;

use app::{Action, Pick};
use gtk::glib;
use hyprdots_common::paste;
use std::cell::RefCell;
use std::rc::Rc;

fn main() -> glib::ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!(
            "hyprdots-emoji {} (gtk {}.{})",
            env!("CARGO_PKG_VERSION"),
            gtk::major_version(),
            gtk::minor_version()
        );
        return glib::ExitCode::SUCCESS;
    }
    let pick = Rc::new(RefCell::new(None));
    let code = app::run(pick.clone());
    if let Some(p) = pick.borrow_mut().take() {
        deliver(p);
    }
    code
}

/// Every pick goes on the clipboard, and Enter or a click also puts it in the window you were in (see `paste`).
fn deliver(pick: Pick) {
    let copied = paste::copy(pick.emoji.as_bytes(), Some("text/plain;charset=utf-8"));
    if pick.action == Action::Type && paste::into_window(Some(&pick.emoji), copied) {
        return;
    }
    let (title, body) = match (copied, pick.action) {
        (true, Action::Copy) => (format!("{} copied", pick.emoji), "Paste it with Ctrl+V"),
        (true, Action::Type) => {
            (format!("{} copied", pick.emoji), "It could not be typed here (is wtype installed?): paste it with Ctrl+V")
        }
        (false, Action::Copy) => ("Emoji picker".to_string(), "Could not copy it: needs wl-clipboard"),
        (false, Action::Type) => {
            ("Emoji picker".to_string(), "Could not type or copy it: needs wtype and wl-clipboard")
        }
    };
    paste::notify("Emoji picker", &title, body);
}
