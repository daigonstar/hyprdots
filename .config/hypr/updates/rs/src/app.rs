//! The Updates window: what is waiting, grouped by where it comes from, with Update now and Schedule. While it updates,
//! a progress bar says how far along it is, and the Terminal drop-down shows the real output. The update runs in a
//! terminal of its own (a pty), so sudo's password and paru's questions are answered there: the drop-down opens by
//! itself when something is waiting for an answer.

use crate::check::{self, Check, Source};
use crate::progress::{self, Plan, Tracker};
use crate::{askpass, review, schedule, theme};
use gtk::{gdk, gio, glib, pango, prelude::*};
use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;
use vte::prelude::*;

pub const APP_ID: &str = "com.hyprdots.updates";
/// A question has to stay on screen this long before the terminal opens for it, so a line that arrives in two pieces
/// does not open it
const ASK_DELAY: Duration = Duration::from_millis(450);

const CSS: &str = "
window.updates { background: var(--tray_solid); color: var(--tray_text); }
.updates .summary { color: var(--tray_muted); font-size: 0.9em; }
.updates .card { background: var(--tray_card); border-radius: 14px; padding: 6px 12px 10px 12px; }
.updates .group { color: var(--tray_muted); font-size: 0.78em; font-weight: 700; letter-spacing: 1px; margin: 12px 0 4px 0; }
.updates .update { padding: 3px 0; }
.updates button.review { padding: 0 6px; margin: 0 -6px; border-radius: 8px; font-weight: normal; }
.updates button.review:hover { background: color-mix(in srgb, var(--tray_accent) 14%, transparent); }
.updates .version { color: var(--tray_muted); font-family: monospace; font-size: 0.9em; }
.updates .tag { background: color-mix(in srgb, var(--tray_attention) 35%, transparent); border-radius: 6px;
                padding: 0 6px; font-size: 0.75em; font-weight: 600; }
.updates .empty { color: var(--tray_muted); font-size: 1.1em; margin: 36px 20px; }
.updates .error { color: var(--tray_attention); font-size: 0.9em; margin-top: 8px; }
.updates progressbar { margin: 0; padding: 0; }
.updates progressbar trough, .updates progressbar trough.empty { min-height: 10px; margin: 0; border-radius: 6px;
                                                                 background: var(--tray_card); }
.updates progressbar progress { min-height: 10px; border-radius: 6px; background: var(--tray_accent); }
.updates .status { font-weight: 600; }
.updates .status.attention { color: var(--tray_attention); }
.updates .percent { color: var(--tray_muted); font-feature-settings: \"tnum\"; }
.updates button.suggested-action { background: var(--tray_accent); color: var(--tray_on_accent); }
.updates .scheduled { background: color-mix(in srgb, var(--tray_accent) 18%, transparent); border-radius: 10px; padding: 4px 4px 4px 12px; }
.updates .terminal { border-radius: 10px; padding: 8px; }
.updates expander title { color: var(--tray_muted); }
.updates .password { background: color-mix(in srgb, var(--tray_accent) 16%, transparent); border-radius: 14px;
                     padding: 12px; margin-bottom: 4px; }
";

const TOUCH_CSS: &str = "
.updates button { min-height: 44px; min-width: 44px; }
.updates .update { padding: 8px 0; }
";

pub fn cache_dir() -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME").filter(|c| !c.is_empty()).map(PathBuf::from);
    cache.unwrap_or_else(|| home().join(".cache")).join("hyprdots")
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn touch_mode() -> bool {
    home().join(".local/state/hyprdots/touch-mode").exists()
}

fn gtk4_css_path() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME").filter(|c| !c.is_empty()).map(PathBuf::from);
    config.unwrap_or_else(|| home().join(".config")).join("gtk-4.0/gtk.css")
}

/// The theme's colours, for the window and the terminal
fn load_css(display: &gdk::Display) -> Vec<(String, String)> {
    let theme_text = fs::read_to_string(home().join(".config/hypr/tray/theme.css")).ok();
    let colours = theme::colours(theme_text.as_deref());
    let solid =
        gdk::RGBA::parse(theme::get(&colours, "tray_bg")).map(|c| c.with_alpha(1.0)).unwrap_or(gdk::RGBA::BLACK);
    let mut names = colours.clone();
    names.push(("tray_solid".into(), solid.to_string()));
    let live = theme::live_block(fs::read_to_string(gtk4_css_path()).ok().as_deref());
    let parts = [
        live,
        theme::variables_css(&names, theme_text.as_deref()),
        CSS.to_string(),
        if touch_mode() { TOUCH_CSS.to_string() } else { String::new() },
    ];
    for (priority, css) in (800u32..).zip(parts) {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(&css);
        gtk::style_context_add_provider_for_display(display, &provider, priority);
    }
    names
}

/// An update that is running
struct Run {
    tracker: Tracker,
    pty: vte::Pty,
    master: Rc<File>,
    size: (i64, i64),
    /// Where sudo asks the window for the password, and the watch on it. None if it could not be set up: then sudo
    /// asks in the terminal, as it would anyway.
    askpass: Option<(askpass::Server, glib::SourceId)>,
}

struct Ui {
    win: gtk::ApplicationWindow,
    subtitle: gtk::Label,
    refresh_btn: gtk::Button,
    list: gtk::Box,
    update_btn: gtk::Button,
    schedule_btn: gtk::MenuButton,
    scheduled: gtk::Box,
    scheduled_label: gtk::Label,
    progress: gtk::Revealer,
    status: gtk::Label,
    percent: gtk::Label,
    bar: gtk::ProgressBar,
    restart_btn: gtk::Button,
    expander: gtk::Expander,
    terminal: vte::Terminal,
    // the Schedule pop-over
    popover: gtk::Popover,
    days: RefCell<Vec<glib::DateTime>>,
    day: gtk::DropDown,
    hour: gtk::SpinButton,
    minute: gtk::SpinButton,
    schedule_error: gtk::Label,

    check: RefCell<Check>,
    checking: Cell<bool>,
    start_after_check: Cell<bool>,
    run: RefCell<Option<Run>>,
    ask: RefCell<Option<glib::SourceId>>,
    // the password card
    password: gtk::Revealer,
    password_label: gtk::Label,
    password_entry: gtk::PasswordEntry,
    /// The sudo waiting for the password
    password_for: RefCell<Option<UnixStream>>,
}

pub fn run() -> glib::ExitCode {
    let app = gtk::Application::new(Some(APP_ID), gio::ApplicationFlags::HANDLES_COMMAND_LINE);
    app.add_main_option(
        "start",
        glib::Char::from(0),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        "Install the updates once they are checked (the scheduled update)",
        None,
    );
    let ui: RefCell<Option<Rc<Ui>>> = RefCell::new(None);
    app.connect_command_line(move |app, cmd| {
        let start = cmd.options_dict().contains("start");
        let ui = ui.borrow_mut().get_or_insert_with(|| build(app)).clone();
        ui.win.present();
        if start {
            // The schedule has done its job: it happens once
            if let Err(e) = schedule::clear() {
                eprintln!("updates: could not remove the schedule: {e}");
            }
            ui.show_schedule();
            ui.start();
        }
        glib::ExitCode::SUCCESS
    });
    app.run()
}

fn build(app: &gtk::Application) -> Rc<Ui> {
    let display = gdk::Display::default().expect("no display");
    let colours = load_css(&display);

    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Updates")
        .default_width(640)
        .default_height(720)
        .css_classes(["updates", theme::LIVE_CLASS])
        .build();

    // Header: title, what was found, and check again
    let header = gtk::HeaderBar::new();
    let titles = gtk::Box::new(gtk::Orientation::Vertical, 0);
    titles.set_valign(gtk::Align::Center);
    titles.append(&gtk::Label::builder().label("Updates").css_classes(["title"]).build());
    let subtitle = gtk::Label::builder().css_classes(["summary"]).build();
    titles.append(&subtitle);
    header.set_title_widget(Some(&titles));
    let refresh_btn = gtk::Button::builder().icon_name("view-refresh-symbolic").tooltip_text("Check again").build();
    header.pack_start(&refresh_btn);
    win.set_titlebar(Some(&header));

    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_top(12);
    body.set_margin_bottom(14);
    body.set_margin_start(14);
    body.set_margin_end(14);

    // The list
    let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
    list.add_css_class("card");
    let scroller = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(140)
        .build();
    body.append(&scroller);

    // Progress
    let progress_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let status_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let status = gtk::Label::builder()
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(pango::EllipsizeMode::End)
        .css_classes(["status"])
        .build();
    let percent = gtk::Label::builder().css_classes(["percent"]).build();
    let restart_btn = gtk::Button::builder().label("Restart now").visible(false).build();
    status_row.append(&status);
    status_row.append(&percent);
    status_row.append(&restart_btn);
    let bar = gtk::ProgressBar::new();
    progress_box.append(&status_row);
    progress_box.append(&bar);
    progress_box.set_valign(gtk::Align::Start);
    let progress = gtk::Revealer::builder().child(&progress_box).valign(gtk::Align::Start).reveal_child(false).build();
    body.append(&progress);

    // The password, when sudo asks for it
    let password_box = gtk::Box::new(gtk::Orientation::Vertical, 8);
    password_box.add_css_class("password");
    let password_label = gtk::Label::builder().xalign(0.0).ellipsize(pango::EllipsizeMode::End).build();
    let password_entry = gtk::PasswordEntry::builder().show_peek_icon(true).hexpand(true).build();
    password_entry.set_placeholder_text(Some("Password"));
    let password_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let password_cancel = gtk::Button::builder().label("Cancel").build();
    let password_ok = gtk::Button::builder().label("Continue").css_classes(["suggested-action"]).build();
    password_row.append(&gtk::Image::from_icon_name("dialog-password-symbolic"));
    password_row.append(&password_entry);
    password_row.append(&password_cancel);
    password_row.append(&password_ok);
    password_box.append(&password_label);
    password_box.append(&password_row);
    let password = gtk::Revealer::builder().child(&password_box).reveal_child(false).build();
    body.append(&password);

    // The terminal drop-down
    let terminal = vte::Terminal::builder().hexpand(true).height_request(260).css_classes(["terminal"]).build();
    terminal.set_scrollback_lines(10_000);
    terminal.set_font(Some(&pango::FontDescription::from_string("monospace 10")));
    let fg = gdk::RGBA::parse(theme::get(&colours, "tray_text")).unwrap_or(gdk::RGBA::WHITE);
    // a shade darker than the window, whatever the theme
    let bg = gdk::RGBA::new(0.0, 0.0, 0.0, 0.35);
    terminal.set_colors(Some(&fg), Some(&bg), &[]);
    let term_scroll = gtk::ScrolledWindow::builder()
        .child(&terminal)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(260)
        .build();
    let expander = gtk::Expander::builder().label("Terminal").child(&term_scroll).build();
    body.append(&expander);

    // Scheduled for … · Cancel
    let scheduled = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    scheduled.add_css_class("scheduled");
    let scheduled_label = gtk::Label::builder().xalign(0.0).hexpand(true).build();
    let cancel_btn = gtk::Button::builder().label("Cancel").css_classes(["flat"]).build();
    scheduled.append(&gtk::Image::from_icon_name("alarm-symbolic"));
    scheduled.append(&scheduled_label);
    scheduled.append(&cancel_btn);
    body.append(&scheduled);

    // Schedule… and Update now
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let (popover, day, hour, minute, schedule_error, schedule_go) = schedule_popover();
    let schedule_btn = gtk::MenuButton::builder().label("Schedule…").popover(&popover).build();
    let update_btn = gtk::Button::builder().label("Update now").css_classes(["suggested-action"]).build();
    actions.append(&schedule_btn);
    actions.append(&gtk::Box::builder().hexpand(true).build());
    actions.append(&update_btn);
    body.append(&actions);

    win.set_child(Some(&body));

    let ui = Rc::new(Ui {
        win,
        subtitle,
        refresh_btn,
        list,
        update_btn,
        schedule_btn,
        scheduled,
        scheduled_label,
        progress,
        status,
        percent,
        bar,
        restart_btn,
        expander,
        terminal,
        popover,
        days: RefCell::new(Vec::new()),
        day,
        hour,
        minute,
        schedule_error,
        check: RefCell::new(Check::default()),
        checking: Cell::new(false),
        start_after_check: Cell::new(false),
        run: RefCell::new(None),
        ask: RefCell::new(None),
        password,
        password_label,
        password_entry,
        password_for: RefCell::new(None),
    });

    let u = ui.clone();
    password_ok.connect_clicked(move |_| u.give_password());
    let u = ui.clone();
    ui.password_entry.connect_activate(move |_| u.give_password());
    let u = ui.clone();
    password_cancel.connect_clicked(move |_| u.refuse_password());
    let u = ui.clone();
    ui.refresh_btn.connect_clicked(move |_| u.refresh());
    let u = ui.clone();
    ui.update_btn.connect_clicked(move |_| u.start());
    let u = ui.clone();
    cancel_btn.connect_clicked(move |_| {
        if let Err(e) = schedule::clear() {
            u.notify("Could not cancel the scheduled update", &e);
        }
        u.show_schedule();
    });
    let u = ui.clone();
    schedule_go.connect_clicked(move |_| u.schedule());
    let u = ui.clone();
    ui.popover.connect_show(move |_| u.fill_days());
    ui.restart_btn.connect_clicked(|_| {
        let _ = Command::new("systemctl").arg("reboot").env_remove("LD_PRELOAD").spawn();
    });
    let u = ui.clone();
    ui.terminal.connect_commit(move |_, text, _| {
        if let Some(run) = u.run.borrow().as_ref() {
            let _ = (&*run.master).write_all(text.as_bytes());
        }
    });
    let u = ui.clone();
    ui.expander.connect_expanded_notify(move |_| {
        let u = u.clone();
        // the terminal has its new size once it is drawn
        glib::idle_add_local_once(move || u.sync_size());
    });
    let u = ui.clone();
    ui.win.connect_close_request(move |win| {
        if u.run.borrow().is_none() {
            return glib::Propagation::Proceed;
        }
        gtk::AlertDialog::builder()
            .modal(true)
            .message("Updates are being installed")
            .detail("Stopping part way could leave the system half updated. The window can close once it has finished.")
            .buttons(["OK"])
            .build()
            .show(Some(win));
        glib::Propagation::Stop
    });
    let keys = gtk::EventControllerKey::new();
    let u = ui.clone();
    keys.connect_key_pressed(move |_, key, _, mods| {
        if key == gdk::Key::Escape && !u.terminal.has_focus() {
            u.win.close();
            return glib::Propagation::Stop;
        }
        if key == gdk::Key::F5 || (key == gdk::Key::r && mods.contains(gdk::ModifierType::CONTROL_MASK)) {
            u.refresh();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    ui.win.add_controller(keys);

    ui.show_schedule();
    ui.refresh();
    ui
}

/// Day, hour and minute, and the button that sets them
fn schedule_popover() -> (gtk::Popover, gtk::DropDown, gtk::SpinButton, gtk::SpinButton, gtk::Label, gtk::Button) {
    let grid = gtk::Grid::builder().row_spacing(8).column_spacing(8).margin_top(6).margin_bottom(6).build();
    grid.set_margin_start(6);
    grid.set_margin_end(6);
    let day = gtk::DropDown::from_strings(&[]);
    let hour = gtk::SpinButton::with_range(0.0, 23.0, 1.0);
    let minute = gtk::SpinButton::with_range(0.0, 55.0, 5.0);
    for spin in [&hour, &minute] {
        spin.set_wrap(true);
        spin.set_orientation(gtk::Orientation::Vertical);
        spin.connect_output(|s| {
            s.set_text(&format!("{:02}", s.value() as i32));
            glib::Propagation::Stop
        });
    }
    let time = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    time.append(&hour);
    time.append(&gtk::Label::new(Some(":")));
    time.append(&minute);
    let note = gtk::Label::builder()
        .label("The window opens then and installs them.\nIf the PC is off, it happens at the next login.")
        .xalign(0.0)
        .css_classes(["summary"])
        .build();
    let error = gtk::Label::builder().xalign(0.0).css_classes(["error"]).visible(false).build();
    let go = gtk::Button::builder().label("Schedule").css_classes(["suggested-action"]).build();
    grid.attach(&gtk::Label::builder().label("Day").xalign(0.0).build(), 0, 0, 1, 1);
    grid.attach(&day, 1, 0, 1, 1);
    grid.attach(&gtk::Label::builder().label("Time").xalign(0.0).build(), 0, 1, 1, 1);
    grid.attach(&time, 1, 1, 1, 1);
    grid.attach(&note, 0, 2, 2, 1);
    grid.attach(&error, 0, 3, 2, 1);
    grid.attach(&go, 0, 4, 2, 1);
    let popover = gtk::Popover::builder().child(&grid).build();
    (popover, day, hour, minute, error, go)
}

impl Ui {
    fn running(&self) -> bool {
        self.run.borrow().is_some()
    }

    fn refresh(self: &Rc<Self>) {
        if self.checking.get() || self.running() {
            return;
        }
        self.checking.set(true);
        self.subtitle.set_text("Checking for updates…");
        self.refresh_btn.set_sensitive(false);
        self.update_btn.set_sensitive(false);
        let ui = self.clone();
        glib::spawn_future_local(async move {
            let check = gio::spawn_blocking(check::run).await.unwrap_or_default();
            ui.checking.set(false);
            ui.refresh_btn.set_sensitive(true);
            ui.show_check(check);
            if ui.start_after_check.take() {
                ui.start();
            }
        });
    }

    fn show_check(self: &Rc<Self>, check: Check) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let n = check.updates.len();
        let now = glib::DateTime::now_local().ok().and_then(|t| t.format("%H:%M").ok()).unwrap_or_default();
        self.subtitle.set_text(&match n {
            0 => format!("Up to date · checked {now}"),
            1 => format!("1 update · checked {now}"),
            _ => format!("{n} updates · checked {now}"),
        });
        if n == 0 && check.errors.is_empty() {
            self.list.append(
                &gtk::Label::builder().label("Everything is up to date").vexpand(true).css_classes(["empty"]).build(),
            );
        }
        for source in Source::ALL {
            let updates: Vec<_> = check.updates.iter().filter(|u| u.source == source).collect();
            if updates.is_empty() {
                continue;
            }
            let mut heading = format!("{} · {}", source.title().to_uppercase(), updates.len());
            if source == Source::Aur {
                heading += " · click one to see what it will build";
            }
            self.list.append(&gtk::Label::builder().label(heading).xalign(0.0).css_classes(["group"]).build());
            for u in updates {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                row.add_css_class("update");
                row.append(
                    &gtk::Label::builder()
                        .label(&u.name)
                        .xalign(0.0)
                        .hexpand(true)
                        .ellipsize(pango::EllipsizeMode::End)
                        // a selectable name would take the click from an AUR row
                        .selectable(source != Source::Aur)
                        .build(),
                );
                if u.needs_restart() {
                    let tag = gtk::Label::builder().label("restart").css_classes(["tag"]).build();
                    tag.set_tooltip_text(Some("Takes a restart to be in use"));
                    row.append(&tag);
                }
                let version = u.version_label();
                row.append(
                    &gtk::Label::builder()
                        .label(version)
                        .xalign(1.0)
                        .ellipsize(pango::EllipsizeMode::Start)
                        .max_width_chars(40)
                        .css_classes(["version"])
                        .build(),
                );
                if source == Source::Aur {
                    // what it will build, in the terminal, before Update now builds it without asking
                    let button = gtk::Button::builder()
                        .child(&row)
                        .css_classes(["flat", "review"])
                        .tooltip_text("See what changed in its build files")
                        .build();
                    let (ui, name, old, new) = (self.clone(), u.name.clone(), u.old.clone(), u.new.clone());
                    button.connect_clicked(move |_| ui.show_build_files(&name, &old, &new));
                    self.list.append(&button);
                } else {
                    self.list.append(&row);
                }
            }
        }
        for e in &check.errors {
            self.list.append(&gtk::Label::builder().label(e).xalign(0.0).wrap(true).css_classes(["error"]).build());
        }
        // a failed official check may hide updates, so Update now still runs pacman then
        self.update_btn.set_sensitive(n > 0 || check.official_failed);
        *self.check.borrow_mut() = check;
    }

    /// Update now: runs the update script in a pty of its own, fed to the terminal and read for the progress bar
    fn start(self: &Rc<Self>) {
        if self.running() {
            return;
        }
        if self.checking.get() {
            self.start_after_check.set(true);
            self.show_status("Checking for updates first…", false);
            return;
        }
        let (plan, aur_names) = {
            let c = self.check.borrow();
            let plan =
                Plan::new(c.count(Source::Official), c.official_failed, c.count(Source::Aur), c.count(Source::Flatpak));
            let names = c.updates.iter().filter(|u| u.source == Source::Aur).map(|u| u.name.clone()).collect();
            (plan, names)
        };
        if plan.stages().is_empty() {
            self.show_status("Nothing to update", false);
            if !self.win.is_active() {
                self.notify("Nothing to update", "Everything was already up to date.");
            }
            return;
        }
        let pty = match vte::Pty::new_sync(vte::PtyFlags::DEFAULT, gio::Cancellable::NONE) {
            Ok(p) => p,
            Err(e) => return self.show_status(&format!("Could not start the update: {e}"), true),
        };
        let master = match pty.fd().try_clone_to_owned() {
            Ok(fd) => Rc::new(File::from(fd)),
            Err(e) => return self.show_status(&format!("Could not start the update: {e}"), true),
        };
        let size = (self.terminal.row_count(), self.terminal.column_count());
        let _ = pty.set_size(size.0 as i32, size.1 as i32);
        self.terminal.reset(true, true);

        // What the update prints, to the terminal and the progress bar
        let ui = self.clone();
        let reader = master.clone();
        glib_unix::unix_fd_add_local(
            master.as_raw_fd(),
            glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR,
            move |_, _| {
                let mut buf = [0u8; 16384];
                loop {
                    match (&*reader).read(&mut buf) {
                        Ok(0) => return glib::ControlFlow::Break,
                        Ok(n) => ui.output(&buf[..n]),
                        Err(e) if e.kind() == ErrorKind::WouldBlock => return glib::ControlFlow::Continue,
                        Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                        // EIO: the update has exited and closed its end
                        Err(_) => return glib::ControlFlow::Break,
                    }
                }
            },
        );

        // sudo asks the window for the password (askpass.rs)
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let askpass = match (askpass::Server::new(&runtime), std::env::current_exe()) {
            (Ok(server), Ok(exe)) => {
                let ui = self.clone();
                let watch =
                    glib_unix::unix_fd_add_local(server.listener.as_raw_fd(), glib::IOCondition::IN, move |_, _| {
                        loop {
                            // the borrow ends before the card opens
                            let stream = ui
                                .run
                                .borrow()
                                .as_ref()
                                .and_then(|r| r.askpass.as_ref())
                                .and_then(|(server, _)| server.listener.accept().ok().map(|(s, _)| s));
                            match stream {
                                Some(stream) => ui.ask_password(stream),
                                None => break,
                            }
                        }
                        glib::ControlFlow::Continue
                    });
                Some((server, watch, exe))
            }
            (Err(e), _) | (_, Err(e)) => {
                eprintln!("updates: sudo will ask in the terminal: {e}");
                None
            }
        };
        let mut env: Vec<String> = std::env::vars()
            .filter(|(k, _)| {
                !matches!(k.as_str(), "LD_PRELOAD" | "TERM" | "COLORTERM" | "COLUMNS" | "LINES" | "SUDO_ASKPASS")
                    && !(askpass.is_some() && k == "PATH")
            })
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        env.push("TERM=xterm-256color".into());
        env.push("COLORTERM=truecolor".into());
        if let Some((server, _, exe)) = &askpass {
            let path = std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin".into());
            env.push(format!("PATH={}:{path}", server.bin_dir().display()));
            env.push(format!("SUDO_ASKPASS={}", exe.display()));
            env.push(format!("{}={}", askpass::ENV, server.socket().display()));
        }
        let env: Vec<&str> = env.iter().map(String::as_str).collect();
        let script = progress::script(&plan);
        let ui = self.clone();
        pty.spawn_async(
            Some(&home().to_string_lossy()),
            &["/bin/bash", "-c", &script],
            &env,
            glib::SpawnFlags::DEFAULT,
            || {},
            -1,
            gio::Cancellable::NONE,
            move |result| match result {
                Ok(pid) => {
                    let ui = ui.clone();
                    glib::child_watch_add_local(pid, move |_, status| {
                        let ui = ui.clone();
                        // let the last of its output arrive first
                        glib::timeout_add_local_once(Duration::from_millis(300), move || ui.finished(status));
                    });
                }
                Err(e) => {
                    ui.run.borrow_mut().take();
                    ui.idle();
                    ui.show_status(&format!("Could not start the update: {e}"), true);
                }
            },
        );

        *self.run.borrow_mut() = Some(Run {
            tracker: Tracker::new(plan).with_aur_names(aur_names),
            pty,
            master,
            size,
            askpass: askpass.map(|(server, watch, _)| (server, watch)),
        });
        self.update_btn.set_sensitive(false);
        self.update_btn.set_label("Updating…");
        self.refresh_btn.set_sensitive(false);
        self.schedule_btn.set_sensitive(false);
        self.restart_btn.set_visible(false);
        self.bar.set_fraction(0.0);
        self.show_status("Starting", false);
        self.percent.set_text("0%");
    }

    fn output(self: &Rc<Self>, bytes: &[u8]) {
        self.terminal.feed(bytes);
        let (fraction, status, waiting) = {
            let mut run = self.run.borrow_mut();
            let Some(run) = run.as_mut() else { return };
            run.tracker.feed(bytes);
            (run.tracker.fraction(), run.tracker.status().to_string(), run.tracker.waiting())
        };
        self.sync_size();
        self.bar.set_fraction(fraction);
        self.percent.set_text(&format!("{:.0}%", fraction * 100.0));
        if waiting {
            if self.ask.borrow().is_none() {
                let ui = self.clone();
                let id = glib::timeout_add_local_once(ASK_DELAY, move || {
                    ui.ask.borrow_mut().take();
                    let still = ui.run.borrow().as_ref().is_some_and(|r| r.tracker.waiting());
                    if still {
                        ui.expander.set_expanded(true);
                        ui.terminal.grab_focus();
                        ui.show_status("Waiting for you: answer in the terminal below", true);
                        if !ui.win.is_active() {
                            ui.notify("The update is waiting for you", "Answer it in the Updates window.");
                        }
                    }
                });
                *self.ask.borrow_mut() = Some(id);
            }
        } else {
            if let Some(id) = self.ask.borrow_mut().take() {
                id.remove();
            }
            self.show_status(&status, false);
        }
    }

    /// The pty follows the terminal's size, so pacman's progress lines fit
    fn sync_size(&self) {
        let mut run = self.run.borrow_mut();
        let Some(run) = run.as_mut() else { return };
        let size = (self.terminal.row_count(), self.terminal.column_count());
        if size != run.size && size.0 > 0 && size.1 > 0 {
            run.size = size;
            let _ = run.pty.set_size(size.0 as i32, size.1 as i32);
        }
    }

    fn finished(self: &Rc<Self>, wait_status: i32) {
        let Some(mut run) = self.run.borrow_mut().take() else { return };
        if let Some(id) = self.ask.borrow_mut().take() {
            id.remove();
        }
        // the watch goes before its socket does; the folder goes with the server
        if let Some((server, watch)) = run.askpass.take() {
            watch.remove();
            drop(server);
        }
        self.password_for.borrow_mut().take();
        self.password_entry.set_text("");
        self.password.set_reveal_child(false);
        // A wait status: the exit code, or 128 + the signal that stopped it
        let code = if wait_status & 0x7f == 0 { (wait_status >> 8) & 0xff } else { 128 + (wait_status & 0x7f) };
        let restart = run.tracker.changed.iter().any(|p| check::is_core(p));
        self.idle();
        let _ = Command::new("pkill").args(["-RTMIN+8", "waybar"]).env_remove("LD_PRELOAD").status();
        match run.tracker.failed() {
            None if code == 0 => {
                self.bar.set_fraction(1.0);
                self.percent.set_text("100%");
                let text = if restart { "Updates installed · restart to finish" } else { "Updates installed" };
                self.show_status(text, false);
                self.restart_btn.set_visible(restart);
                if !self.win.is_active() {
                    let body = if restart { "Restart to start using them." } else { "Everything is up to date." };
                    self.notify("Updates installed", body);
                }
            }
            failed => {
                let part = match failed.map(|(s, _)| s) {
                    Some(progress::Stage::Repo) => "The official packages did not update",
                    Some(progress::Stage::Aur) => "The AUR packages did not all update",
                    Some(progress::Stage::Flatpak) => "The Flatpak apps did not all update",
                    None => "The update stopped",
                };
                self.show_status(&format!("{part}: see the terminal"), true);
                self.expander.set_expanded(true);
                if !self.win.is_active() {
                    self.notify(part, "See the terminal in the Updates window.");
                }
            }
        }
        self.refresh();
    }

    /// An AUR update's build files, and what changed in them, in the terminal. Not while an update is using it.
    fn show_build_files(self: &Rc<Self>, name: &str, old: &str, new: &str) {
        if self.running() {
            return;
        }
        self.terminal.reset(true, true);
        self.terminal.feed(&review::for_terminal(&format!("Fetching the build files for {name}…\n")));
        self.expander.set_expanded(true);
        let (ui, name, old, new) = (self.clone(), name.to_string(), old.to_string(), new.to_string());
        glib::spawn_future_local(async move {
            let text = gio::spawn_blocking(move || review::build_files(&name, &old, &new))
                .await
                .unwrap_or_else(|_| "Could not read its build files.\n".into());
            // an update started meanwhile has the terminal now
            if ui.running() {
                return;
            }
            ui.terminal.reset(true, true);
            ui.terminal.feed(&review::for_terminal(&text));
            // from the top: the terminal follows the end, so scroll back up once it has laid the text out
            let ui = ui.clone();
            glib::timeout_add_local_once(Duration::from_millis(60), move || {
                if let Some(adj) = ui.terminal.vadjustment()
                    && !ui.running()
                {
                    adj.set_value(adj.lower());
                }
            });
        });
    }

    /// sudo wants the password: the card opens, and the window comes forward
    fn ask_password(self: &Rc<Self>, stream: UnixStream) {
        let prompt = askpass::read_prompt(&stream);
        // sudo says "Sorry, try again." in the terminal before asking again; asked again without it (a later sudo
        // whose remembered password ran out) is not a wrong password
        let wrong = self.run.borrow_mut().as_mut().is_some_and(|r| r.tracker.take_wrong_password());
        let text = if wrong {
            "That password did not work. Try again.".to_string()
        } else if prompt.to_lowercase().contains("password") {
            "Your password, to install the updates".to_string()
        } else {
            prompt
        };
        self.password_label.set_text(&text);
        *self.password_for.borrow_mut() = Some(stream);
        self.password.set_reveal_child(true);
        self.show_status("Waiting for your password", true);
        self.win.present();
        self.password_entry.grab_focus();
        if !self.win.is_active() {
            self.notify("The update needs your password", "Enter it in the Updates window.");
        }
    }

    fn give_password(&self) {
        let Some(stream) = self.password_for.borrow_mut().take() else { return };
        let text = self.password_entry.text();
        self.password_entry.set_text("");
        askpass::answer(stream, &text);
        self.password.set_reveal_child(false);
        self.show_status("Starting", false);
    }

    /// Cancel: sudo hears nothing and gives up, and the update stops there
    fn refuse_password(&self) {
        self.password_for.borrow_mut().take();
        self.password_entry.set_text("");
        self.password.set_reveal_child(false);
    }

    /// Buttons back as they are when nothing is running
    fn idle(&self) {
        self.update_btn.set_label("Update now");
        self.refresh_btn.set_sensitive(true);
        self.schedule_btn.set_sensitive(true);
    }

    fn show_status(&self, text: &str, attention: bool) {
        self.progress.set_reveal_child(true);
        self.status.set_text(text);
        if attention {
            self.status.add_css_class("attention");
        } else {
            self.status.remove_css_class("attention");
        }
    }

    fn show_schedule(&self) {
        match schedule::current() {
            Some(when) => {
                self.scheduled_label.set_text(&format!("Updates scheduled for {}", pretty_time(&when)));
                self.scheduled.set_visible(true);
            }
            None => self.scheduled.set_visible(false),
        }
    }

    /// The next seven days, and a time: 22:00, or the one already scheduled
    fn fill_days(&self) {
        let Ok(now) = glib::DateTime::now_local() else { return };
        let days: Vec<glib::DateTime> = (0..7).filter_map(|d| now.add_days(d).ok()).collect();
        let names: Vec<String> = days
            .iter()
            .enumerate()
            .map(|(i, d)| match i {
                0 => "Today".to_string(),
                1 => "Tomorrow".to_string(),
                _ => d.format("%A %-d %b").map(|s| s.to_string()).unwrap_or_default(),
            })
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        self.day.set_model(Some(&gtk::StringList::new(&names)));
        let (mut day, mut hour, mut minute) = (if now.hour() >= 22 { 1 } else { 0 }, 22, 0);
        if let Some(when) = schedule::current().and_then(|w| parse_time(&w))
            && let Some(i) = days.iter().position(|d| d.ymd() == when.ymd())
        {
            (day, hour, minute) = (i as u32, when.hour(), when.minute());
        }
        self.day.set_selected(day);
        self.hour.set_value(hour as f64);
        self.minute.set_value(minute as f64);
        self.schedule_error.set_visible(false);
        *self.days.borrow_mut() = days;
    }

    fn schedule(&self) {
        let days = self.days.borrow();
        let Some(day) = days.get(self.day.selected() as usize) else { return };
        let (y, m, d) = day.ymd();
        let when = glib::DateTime::from_local(y, m, d, self.hour.value() as i32, self.minute.value() as i32, 0.0);
        let Ok(when) = when else { return };
        if glib::DateTime::now_local().is_ok_and(|now| when <= now) {
            self.schedule_error.set_text("That time has passed");
            self.schedule_error.set_visible(true);
            return;
        }
        let text = when.format("%Y-%m-%d %H:%M").map(|s| s.to_string()).unwrap_or_default();
        match schedule::set(&text) {
            Ok(()) => {
                self.popover.popdown();
                self.show_schedule();
            }
            Err(e) => {
                self.schedule_error.set_text(&format!("Could not schedule it: {e}"));
                self.schedule_error.set_visible(true);
            }
        }
    }

    fn notify(&self, title: &str, body: &str) {
        let _ = Command::new("notify-send")
            .args(["-a", "Updates", "-i", "system-software-update", "--", title, body])
            .env_remove("LD_PRELOAD")
            .spawn();
    }
}

fn parse_time(text: &str) -> Option<glib::DateTime> {
    let (date, time) = text.split_once(' ')?;
    let mut d = date.split('-').map(|p| p.parse::<i32>().ok());
    let (y, m, day) = (d.next()??, d.next()??, d.next()??);
    let (h, min) = time.split_once(':')?;
    glib::DateTime::from_local(y, m, day, h.parse().ok()?, min.parse().ok()?, 0.0).ok()
}

/// `2026-12-05 22:00` as `today at 22:00`, `tomorrow at 22:00` or `Monday 7 Dec at 22:00`
fn pretty_time(text: &str) -> String {
    let Some(when) = parse_time(text) else { return text.to_string() };
    let time = when.format("%H:%M").map(|s| s.to_string()).unwrap_or_default();
    let today = glib::DateTime::now_local().ok();
    let tomorrow = today.as_ref().and_then(|t| t.add_days(1).ok());
    if today.is_some_and(|t| t.ymd() == when.ymd()) {
        format!("today at {time}")
    } else if tomorrow.is_some_and(|t| t.ymd() == when.ymd()) {
        format!("tomorrow at {time}")
    } else {
        format!("{} at {time}", when.format("%A %-d %b").map(|s| s.to_string()).unwrap_or_default())
    }
}
