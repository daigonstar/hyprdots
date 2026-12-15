//! Clipboard history (Super+Ctrl+C): what you copied, newest first, pictures as pictures. Type to search, Enter pastes
//! it into the window you were in, Ctrl+P pins it so it is never forgotten, Delete removes it. clipvault keeps the
//! history (scripts/clipboard-watch.sh); this is the window over it, and clipboard.sh falls back to rofi without it.
//!
//!   hyprdots-clipboard             the window
//!   hyprdots-clipboard --version   print the version (also shows the binary still links: the build script checks this)

mod app;
mod pins;
mod store;

use app::{Action, Pick};
use gtk::glib;
use hyprdots_common::paste;
use std::cell::RefCell;
use std::rc::Rc;

fn main() -> glib::ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!(
            "hyprdots-clipboard {} (gtk {}.{})",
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

/// The pick goes back on the clipboard, and Enter or a click also pastes it into the window you were in.
fn deliver(pick: Pick) {
    let copied = paste::copy(&pick.bytes, pick.mime.as_deref());
    if pick.action == Action::Type && paste::into_window(pick.text.as_deref(), copied) {
        return;
    }
    let (title, body) = match (copied, pick.action) {
        (true, Action::Copy) => ("Copied", "Paste it with Ctrl+V"),
        (true, Action::Type) => ("Copied", "It could not be pasted here: paste it with Ctrl+V"),
        (false, _) => ("Clipboard history", "Could not copy it: needs wl-clipboard"),
    };
    paste::notify("Clipboard history", title, body);
}
