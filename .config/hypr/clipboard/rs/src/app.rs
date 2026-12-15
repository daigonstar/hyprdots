//! The window: a card over the screen with a search box, then pinned entries and the history in one list, pictures
//! as thumbnails. The keyboard drives everything while the search box keeps the focus, so typing always searches.

use crate::pins::{self, Pin, Pins};
use crate::store::{self, Entry};
use gtk::{gdk, gio, glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use hyprdots_common::{paths, theme};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Enter presses this soon after opening are ignored: they belong to whatever opened the window
const ENTER_GRACE: Duration = Duration::from_millis(300);
const PAGE: i64 = 6;
/// Pictures are shown this big (the longer side, in pixels)
const THUMB: i32 = 64;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    /// Pasted into the window you were in
    Type,
    /// Only put on the clipboard
    Copy,
}

pub struct Pick {
    pub bytes: Vec<u8>,
    /// None for text (wl-copy works it out)
    pub mime: Option<String>,
    /// The text, so a terminal can have it typed; None for a picture
    pub text: Option<String>,
    pub action: Action,
}

/// One line of the list
#[derive(Clone)]
enum Row {
    Pin(usize),
    Entry(Entry),
}

const CSS: &str = "
window.clipboard { background: transparent; }
.backdrop { background: rgba(0, 0, 0, 0.18); }
.panel { background: var(--tray_solid); color: var(--tray_text); border-radius: 18px; padding: 14px 14px 10px 14px;
         border: 1px solid color-mix(in srgb, var(--tray_accent) 55%, transparent); box-shadow: 0 18px 60px rgba(0, 0, 0, 0.5); }
.panel label { color: var(--tray_text); }
entry.search { min-height: 40px; font-size: 1.15em; background: var(--tray_card); border: none; border-radius: 12px;
               box-shadow: none; outline: none; padding: 0 10px; color: var(--tray_text); caret-color: var(--tray_accent); }
entry.search image { color: var(--tray_accent); }
.heading { color: var(--tray_muted); font-size: 0.78em; font-weight: 700; letter-spacing: 1px; margin: 10px 4px 4px 4px; }
listview, listview > row, scrolledwindow, viewport { background: none; padding: 0; }
listview > row { border-radius: 10px; transition: background-color 90ms ease-out; margin: 1px 0; }
listview > row:hover { background: var(--tray_card); }
listview > row:selected { background: color-mix(in srgb, var(--tray_accent) 38%, transparent); }
.entry { padding: 8px 10px; }
.entry .text { font-size: 1.0em; }
.entry .meta { color: var(--tray_muted); font-size: 0.8em; }
.entry .pin { color: var(--tray_accent); font-size: 0.8em; font-weight: 700; }
.thumb { border-radius: 6px; background: var(--tray_card); }
.empty { color: var(--tray_muted); margin: 40px 30px; }
.foot { margin-top: 8px; padding-top: 8px; border-top: 1px solid color-mix(in srgb, var(--tray_text) 12%, transparent); }
.hint { color: var(--tray_muted); font-size: 0.82em; }
scrollbar { background: none; }
";
const TOUCH_CSS: &str = "
.entry { padding: 14px 12px; }
.entry .text { font-size: 1.1em; }
";

struct Ui {
    app: gtk::Application,
    win: gtk::ApplicationWindow,
    history: RefCell<Vec<Entry>>,
    pins: RefCell<Pins>,
    rows: RefCell<Vec<Row>>,
    model: gtk::StringList,
    selection: gtk::SingleSelection,
    list: gtk::ListView,
    entry: gtk::SearchEntry,
    heading: gtk::Label,
    stack: gtk::Stack,
    empty: gtk::Label,
    /// Thumbnails already made, by clipvault id
    thumbs: RefCell<HashMap<u64, Option<gdk::Texture>>>,
    pick: Rc<RefCell<Option<Pick>>>,
    now: i64,
    opened: Instant,
    enter: Cell<Option<Action>>,
}

pub fn run(pick: Rc<RefCell<Option<Pick>>>) -> glib::ExitCode {
    let app = gtk::Application::new(Some("com.hyprdots.clipboard"), gio::ApplicationFlags::NON_UNIQUE);
    app.connect_activate(move |app| build(app, pick.clone()));
    let argv0 = std::env::args().next().unwrap_or_else(|| "hyprdots-clipboard".into());
    app.run_with_args(&[argv0])
}

fn build(app: &gtk::Application, pick: Rc<RefCell<Option<Pick>>>) {
    let display = gdk::Display::default().expect("no display");
    theme::install(&display, CSS, TOUCH_CSS);

    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Clipboard history")
        .css_classes(["clipboard", theme::LIVE_CLASS])
        .build();
    if gtk4_layer_shell::is_supported() {
        win.init_layer_shell();
        win.set_namespace(Some("hyprdots-clipboard"));
        win.set_layer(Layer::Overlay);
        win.set_keyboard_mode(KeyboardMode::Exclusive);
        win.set_exclusive_zone(-1);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            win.set_anchor(edge, true);
        }
    } else {
        win.set_default_size(640, 620);
    }

    let backdrop = gtk::Box::builder().css_classes(["backdrop"]).build();
    let panel = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["panel"])
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .vexpand(true)
        .width_request(if paths::touch_mode() { 620 } else { 560 })
        .build();
    backdrop.append(&panel);
    win.set_child(Some(&backdrop));

    let entry = gtk::SearchEntry::builder()
        .css_classes(["search"])
        .placeholder_text("Search what you copied")
        .hexpand(true)
        .build();
    entry.set_search_delay(0);
    panel.append(&entry);

    let heading = gtk::Label::builder().xalign(0.0).css_classes(["heading"]).build();
    panel.append(&heading);

    let model = gtk::StringList::new(&[]);
    let selection = gtk::SingleSelection::builder().model(&model).autoselect(true).can_unselect(false).build();
    let list = gtk::ListView::builder().model(&selection).single_click_activate(true).can_focus(false).build();
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(if paths::touch_mode() { 460 } else { 420 })
        .child(&list)
        .build();
    let empty = gtk::Label::builder().wrap(true).justify(gtk::Justification::Center).css_classes(["empty"]).build();
    let stack = gtk::Stack::new();
    stack.add_named(&scroller, Some("list"));
    stack.add_named(&empty, Some("empty"));
    panel.append(&stack);

    let foot = gtk::Box::builder().css_classes(["foot"]).build();
    foot.append(
        &gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .label("Enter pastes · Shift+Enter copies · Ctrl+P pins · Delete removes")
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["hint"])
            .build(),
    );
    panel.append(&foot);

    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let ui = Rc::new(Ui {
        app: app.clone(),
        win: win.clone(),
        history: RefCell::new(store::list()),
        pins: RefCell::new(Pins::load(&pins::dir())),
        rows: RefCell::new(Vec::new()),
        model,
        selection,
        list,
        entry,
        heading,
        stack,
        empty,
        thumbs: RefCell::new(HashMap::new()),
        pick,
        now,
        opened: Instant::now(),
        enter: Cell::new(None),
    });
    connect(&ui, &backdrop, &panel);
    ui.refresh();
    win.present();
    ui.entry.grab_focus();
}

/// The widgets of one list row, made once and filled for whichever row it shows.
fn row_widget() -> gtk::Box {
    let row = gtk::Box::builder().spacing(12).css_classes(["entry"]).build();
    // An Image, not a Picture: it draws the picture at a fixed size, where a Picture asks for the picture's own size
    let thumb = gtk::Image::builder().css_classes(["thumb"]).pixel_size(THUMB).visible(false).build();
    let words = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .spacing(2)
        .build();
    let text = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .lines(2)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .width_chars(20)
        .max_width_chars(60)
        .css_classes(["text"])
        .build();
    let meta = gtk::Box::builder().spacing(8).build();
    meta.append(&gtk::Label::builder().label("PINNED").css_classes(["pin"]).visible(false).build());
    meta.append(&gtk::Label::builder().xalign(0.0).css_classes(["meta"]).build());
    words.append(&text);
    words.append(&meta);
    row.append(&thumb);
    row.append(&words);
    row
}

fn connect(ui: &Rc<Ui>, backdrop: &gtk::Box, panel: &gtk::Box) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        item.set_child(Some(&row_widget()));
    });
    let me = ui.clone();
    factory.connect_bind(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let Some(position) = item.item().and_downcast::<gtk::StringObject>().and_then(|s| s.string().parse().ok())
        else {
            return;
        };
        if let Some(row) = item.child().and_downcast::<gtk::Box>() {
            me.fill(&row, position);
        }
    });
    ui.list.set_factory(Some(&factory));

    let me = ui.clone();
    ui.list.connect_activate(move |_, position| me.choose(position, Action::Type));
    let me = ui.clone();
    ui.entry.connect_search_changed(move |_| me.refresh());

    // A click beside the card closes it
    let outside = gtk::GestureClick::new();
    let (me, card, area) = (ui.clone(), panel.clone(), backdrop.clone());
    outside.connect_pressed(move |_, _, x, y| {
        let inside = area.pick(x, y, gtk::PickFlags::DEFAULT).is_some_and(|w| w == card || w.is_ancestor(&card));
        if !inside {
            me.close();
        }
    });
    backdrop.add_controller(outside);

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let me = ui.clone();
    keys.connect_key_pressed(move |_, key, _, mods| me.key(key, mods));
    let me = ui.clone();
    keys.connect_key_released(move |_, key, _, _| me.key_released(key));
    ui.win.add_controller(keys);
}

impl Ui {
    fn query(&self) -> String {
        self.entry.text().trim().to_string()
    }

    /// Pins first, then the history, both narrowed by the search.
    fn refresh(&self) {
        let query = self.query();
        let mut rows = Vec::new();
        {
            let pins = self.pins.borrow();
            rows.extend(
                pins.list
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| store::matches(&p.preview, &query))
                    .map(|(i, _)| Row::Pin(i)),
            );
            // A pinned entry is not shown twice
            let pinned: Vec<&str> = pins.list.iter().filter_map(|p| p.text.as_deref()).collect();
            rows.extend(
                self.history
                    .borrow()
                    .iter()
                    .filter(|e| store::matches(&e.preview, &query))
                    .filter(|e| e.mime.is_some() || !pinned.iter().any(|t| one_line(t) == e.preview))
                    .cloned()
                    .map(Row::Entry),
            );
        }
        let count = rows.len();
        let pinned = rows.iter().filter(|r| matches!(r, Row::Pin(_))).count();
        *self.rows.borrow_mut() = rows;
        let positions: Vec<String> = (0..count).map(|i| i.to_string()).collect();
        let refs: Vec<&str> = positions.iter().map(String::as_str).collect();
        self.model.splice(0, self.model.n_items(), &refs);

        self.heading.set_text(&match (query.is_empty(), pinned) {
            (false, _) => format!("{count} FOUND"),
            (true, 0) => format!("{count} COPIED"),
            (true, p) => format!("{p} PINNED · {} COPIED", count - p),
        });
        if count == 0 {
            self.empty.set_text(&if !query.is_empty() {
                format!("Nothing you copied matches “{query}”.")
            } else {
                "Nothing copied yet. What you copy shows up here, pictures too.\n\
                 Passwords copied from a password manager are never kept."
                    .into()
            });
            self.stack.set_visible_child_name("empty");
        } else {
            self.stack.set_visible_child_name("list");
            self.select(0);
        }
    }

    fn fill(&self, row: &gtk::Box, position: usize) {
        let Some(r) = self.rows.borrow().get(position).cloned() else { return };
        let thumb = row.first_child().and_downcast::<gtk::Image>().unwrap();
        let words = row.last_child().and_downcast::<gtk::Box>().unwrap();
        let text = words.first_child().and_downcast::<gtk::Label>().unwrap();
        let meta = words.last_child().and_downcast::<gtk::Box>().unwrap();
        let pin_mark = meta.first_child().and_downcast::<gtk::Label>().unwrap();
        let when = meta.last_child().and_downcast::<gtk::Label>().unwrap();

        let (preview, texture, ago, pinned) = match &r {
            Row::Pin(i) => {
                let pins = self.pins.borrow();
                let Some(pin) = pins.list.get(*i) else { return };
                let texture = pin_texture(&pins, pin);
                (pin.preview.clone(), texture, String::new(), true)
            }
            Row::Entry(e) => {
                let texture = if e.is_image() { self.thumb(e.id) } else { None };
                (e.preview.clone(), texture, store::ago(&e.when, self.now), false)
            }
        };
        text.set_text(&preview);
        thumb.set_paintable(texture.as_ref());
        thumb.set_pixel_size(THUMB);
        thumb.set_visible(texture.is_some());
        pin_mark.set_visible(pinned);
        when.set_text(&ago);
    }

    fn thumb(&self, id: u64) -> Option<gdk::Texture> {
        self.thumbs
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| store::get(id).and_then(|b| gdk::Texture::from_bytes(&glib::Bytes::from_owned(b)).ok()))
            .clone()
    }

    fn select(&self, position: u32) {
        self.selection.set_selected(position);
        self.list.scroll_to(position, gtk::ListScrollFlags::NONE, None);
    }

    fn move_by(&self, step: i64) {
        let n = self.model.n_items() as i64;
        if n > 0 {
            self.select((self.selection.selected() as i64 + step).clamp(0, n - 1) as u32);
        }
    }

    /// The selected row's content: bytes, MIME type (None for text) and a one-line preview.
    fn content(&self, position: u32) -> Option<(Vec<u8>, Option<String>, String)> {
        let row = self.rows.borrow().get(position as usize).cloned()?;
        match row {
            Row::Pin(i) => {
                let pins = self.pins.borrow();
                let pin = pins.list.get(i)?;
                Some((pins.bytes(pin)?, pin.mime.clone(), pin.preview.clone()))
            }
            Row::Entry(e) => Some((store::get(e.id)?, e.mime.clone(), e.preview.clone())),
        }
    }

    fn choose(&self, position: u32, action: Action) {
        let Some((bytes, mime, _)) = self.content(position) else { return };
        let text = if mime.is_none() { String::from_utf8(bytes.clone()).ok() } else { None };
        *self.pick.borrow_mut() = Some(Pick { bytes, mime, text, action });
        self.close();
    }

    fn toggle_pin(&self) {
        let position = self.selection.selected();
        let Some((bytes, mime, preview)) = self.content(position) else { return };
        let result = self.pins.borrow_mut().toggle(&bytes, mime.as_deref(), &preview);
        if let Err(e) = result {
            eprintln!("clipboard: could not save the pins: {e}");
        }
        self.refresh_keeping(position);
    }

    /// Delete: unpins a pin, and removes a history entry from clipvault.
    fn remove(&self) {
        let position = self.selection.selected();
        let Some(row) = self.rows.borrow().get(position as usize).cloned() else { return };
        match row {
            Row::Pin(i) => {
                if let Err(e) = self.pins.borrow_mut().remove(i) {
                    eprintln!("clipboard: could not save the pins: {e}");
                }
            }
            Row::Entry(e) => {
                if store::delete(e.id) {
                    self.history.borrow_mut().retain(|h| h.id != e.id);
                }
            }
        }
        self.refresh_keeping(position);
    }

    fn refresh_keeping(&self, position: u32) {
        self.refresh();
        let n = self.model.n_items();
        if n > 0 {
            self.select(position.min(n - 1));
        }
    }

    fn close(&self) {
        self.win.set_visible(false);
        self.app.quit();
    }

    fn key_released(&self, key: gdk::Key) {
        if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter)
            && let Some(action) = self.enter.take()
        {
            self.choose(self.selection.selected(), action);
        }
    }

    fn key(&self, key: gdk::Key, mods: gdk::ModifierType) -> glib::Propagation {
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
        match key {
            gdk::Key::Escape => self.close(),
            // Chosen on release, and only after a press made here: the Enter that ran the launch command is often
            // still down when the window opens, and would otherwise paste the newest entry at once
            gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter => {
                if self.opened.elapsed() >= ENTER_GRACE {
                    self.enter.set(Some(if shift { Action::Copy } else { Action::Type }));
                }
            }
            gdk::Key::Up => self.move_by(-1),
            gdk::Key::Down => self.move_by(1),
            gdk::Key::Page_Up => self.move_by(-PAGE),
            gdk::Key::Page_Down => self.move_by(PAGE),
            gdk::Key::Home if ctrl => self.move_by(i64::MIN / 2),
            gdk::Key::End if ctrl => self.move_by(i64::MAX / 2),
            gdk::Key::p | gdk::Key::P if ctrl => self.toggle_pin(),
            // Delete in an empty search box, or Ctrl+Delete anywhere, so it still deletes text while you type
            gdk::Key::Delete | gdk::Key::KP_Delete if ctrl || self.entry.text().is_empty() => self.remove(),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    }
}

fn pin_texture(pins: &Pins, pin: &Pin) -> Option<gdk::Texture> {
    if !pin.mime.as_deref().is_some_and(|m| m.starts_with("image/")) {
        return None;
    }
    gdk::Texture::from_filename(pins.path_of(pin)?).ok()
}

/// Text as clipvault's list shows it: whitespace runs as single spaces
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_line() {
        assert_eq!(super::one_line("line one\nline two\twith tab"), "line one line two with tab");
        assert_eq!(super::one_line("  x  "), "x");
    }
}
