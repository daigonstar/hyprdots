//! Updates (the update icon on the bar): what is waiting from the official repos, the AUR and Flatpak, with Update now
//! or Schedule, a progress bar while it runs, and a drop-down onto the terminal it runs in. Replaces opening a terminal
//! that ran paru, which updates/updates.sh still falls back to.
//!
//!   hyprdots-updates             the window (a second start brings the open one forward)
//!   hyprdots-updates --start     the window, and install the updates once they are checked (the scheduled update)
//!   hyprdots-updates PROMPT      (with HYPRDOTS_UPDATES_ASKPASS set) sudo's password helper, see askpass.rs
//!   hyprdots-updates --version   print the version (also shows the binary still links: the build script checks this)

mod app;
mod askpass;
mod check;
mod progress;
mod review;
mod schedule;
mod theme;

use gtk::glib;

fn main() -> glib::ExitCode {
    // Run by sudo during an update, for the password (see askpass.rs)
    if let Ok(socket) = std::env::var(askpass::ENV) {
        let prompt = std::env::args().nth(1).unwrap_or_default();
        let answered = askpass::client(&socket, &prompt) == std::process::ExitCode::SUCCESS;
        return if answered { glib::ExitCode::SUCCESS } else { glib::ExitCode::FAILURE };
    }
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!(
            "hyprdots-updates {} (gtk {}.{})",
            env!("CARGO_PKG_VERSION"),
            gtk::major_version(),
            gtk::minor_version()
        );
        return glib::ExitCode::SUCCESS;
    }
    app::run()
}
