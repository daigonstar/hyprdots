#!/usr/bin/env python3
"""Spotify / media desktop card: bottom-left GTK3 + layer-shell widget that works like notes.

Runs in the background as `hyprdots-spotify.service` and toggles on SIGUSR1 (Super+M or spotify.sh).
`click_away.lua` sends SIGUSR2 on clicks outside to hide it unless pinned.
"""

from __future__ import annotations

import fcntl
import json
import os
import shlex
import shutil
import signal
import subprocess
import sys
import threading
from math import pi
from pathlib import Path

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
gi.require_version("GdkPixbuf", "2.0")
gi.require_version("GLibUnix", "2.0")
from gi.repository import Gdk, GdkPixbuf, Gio, GLib, GLibUnix, Gtk, GtkLayerShell, Pango

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import mpris  # noqa: E402

THEME = HERE.parent / "tray/theme.css"
LOCK = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "hyprdots-spotify.lock"
READY = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / "hyprdots-spotify.ready"
PIN_STATE = Path(os.environ.get("XDG_STATE_HOME", Path.home() / ".local/state")) / "hyprdots-spotify/pinned"

WIDTH = 350
ART_SIZE = 72
EDGE = 14

ICON = {
    "spotify": "\U000f04c7",
    "music": "\U000f075a",
    "prev": "\U000f04ae",
    "play": "\U000f040a",
    "pause": "\U000f03e4",
    "next": "\U000f04ad",
    "pin": "\U000f0403",
    "close": "\U000f0156",
    "open": "\U000f03cc",
}

DEFAULT_THEME = """
@define-color tray_bg rgba(27, 26, 27, 0.9);
@define-color tray_text #F9F8F9;
@define-color tray_card rgba(128, 128, 128, 0.18);
@define-color tray_accent #7aa2f7;
@define-color tray_on_accent #1B1A1B;
@define-color tray_muted #9a9a9a;
"""

CSS = """
window { background: transparent; }
#spotify-card {
    background: @tray_bg; color: @tray_text; border-radius: 16px; padding: 14px;
    box-shadow: 0 6px 20px 0 rgba(0, 0, 0, 0.6); margin: 10px;
    border: 1px solid alpha(@tray_accent, 0.55);
}
label { color: @tray_text; font-size: 13px; }
button { all: unset; }
.badge { color: @tray_accent; font-size: 12px; font-weight: 700; }
.track-title { font-size: 14px; font-weight: 700; }
.track-sub { color: @tray_muted; font-size: 12px; }
.time-label { color: @tray_muted; font-size: 11px; }
.ctl-btn {
    border-radius: 99px; min-width: 32px; min-height: 32px;
    background: transparent; transition: background-color 150ms ease;
}
.ctl-btn label { font-size: 17px; color: @tray_text; }
.ctl-btn:hover { background: alpha(@tray_accent, 0.22); }
.ctl-btn.dim label { color: @tray_muted; }
.ctl-btn.pinned { background: alpha(@tray_accent, 0.25); }
.ctl-btn.pinned label { color: @tray_accent; }
.play-btn {
    border-radius: 99px; min-width: 38px; min-height: 38px;
    background: @tray_accent; transition: opacity 150ms ease;
}
.play-btn label { font-size: 19px; color: @tray_on_accent; }
.play-btn:hover { opacity: 0.88; }
.launch-btn {
    background: alpha(@tray_accent, 0.22); border: 1px solid alpha(@tray_accent, 0.45);
    border-radius: 10px; padding: 6px 14px; font-size: 12px; font-weight: 700;
    transition: background-color 150ms ease;
}
.launch-btn:hover { background: @tray_accent; color: @tray_on_accent; }
scale { padding: 4px 0; }
scale trough { background: @tray_card; border-radius: 99px; min-height: 5px; }
scale highlight { background: @tray_accent; border-radius: 99px; min-height: 5px; }
scale slider { background: @tray_text; border-radius: 99px; min-width: 12px; min-height: 12px; margin: -4px 0; }
"""


def hand_cursor(widget: Gtk.Widget) -> None:
    widget.connect("realize", lambda w: w.get_window() and w.get_window().set_cursor(
        Gdk.Cursor.new_from_name(w.get_display(), "pointer")))


def make_label(text: str = "", cls: str | None = None, ellipsize: bool = False) -> Gtk.Label:
    lbl = Gtk.Label(label=text)
    lbl.set_xalign(0.0)
    if cls:
        lbl.get_style_context().add_class(cls)
    if ellipsize:
        lbl.set_ellipsize(Pango.EllipsizeMode.END)
    return lbl


class CoverArt(Gtk.DrawingArea):
    """Rounded-corner album art, or a music icon when no cover is available."""

    def __init__(self, size: int = ART_SIZE):
        super().__init__()
        self.size = size
        self.pixbuf: GdkPixbuf.Pixbuf | None = None
        self.set_size_request(size, size)
        self.connect("draw", self._draw)

    def set_image(self, path: Path | None) -> None:
        if path is None:
            self.pixbuf = None
        else:
            try:
                self.pixbuf = GdkPixbuf.Pixbuf.new_from_file_at_scale(str(path), self.size, self.size, True)
            except GLib.Error:
                self.pixbuf = None
        self.queue_draw()

    def _draw(self, _widget, cr) -> bool:
        s = self.size
        r = 12
        cr.new_sub_path()
        cr.arc(s - r, r, r, -pi / 2, 0)
        cr.arc(s - r, s - r, r, 0, pi / 2)
        cr.arc(r, s - r, r, pi / 2, pi)
        cr.arc(r, r, r, pi, 3 * pi / 2)
        cr.close_path()
        if self.pixbuf is not None:
            cr.clip()
            Gdk.cairo_set_source_pixbuf(cr, self.pixbuf, 0, 0)
            cr.paint()
        else:
            cr.set_source_rgba(0.5, 0.5, 0.5, 0.18)
            cr.fill()
            layout = self.create_pango_layout(ICON["music"])
            layout.set_font_description(Pango.FontDescription("24"))
            w, h = layout.get_pixel_size()
            cr.set_source_rgba(0.75, 0.75, 0.75, 0.7)
            cr.move_to((s - w) / 2, (s - h) / 2)
            from gi.repository import PangoCairo
            PangoCairo.show_layout(cr, layout)
        return False


class SpotifyCard(Gtk.Window):
    def __init__(self):
        super().__init__()
        self.set_decorated(False)
        self.set_app_paintable(True)
        visual = self.get_screen().get_rgba_visual()
        if visual:
            self.set_visual(visual)

        self.pinned = PIN_STATE.exists()
        self.current_player = "spotify"
        self.current_art_url = ""
        self.track_length = 0.0
        self.seeking = False
        self.poll_timer: int | None = None

        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_namespace(self, "hyprdots-spotify")
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.TOP)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.BOTTOM, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.NONE)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.BOTTOM, EDGE)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.LEFT, EDGE)

        self.add(self._build())
        self.get_child().show_all()
        self._update_pin_button()

    def _build(self) -> Gtk.Widget:
        card = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        card.set_name("spotify-card")
        card.set_size_request(WIDTH, -1)

        # Header: Spotify badge + Open / Pin / Close
        head = Gtk.Box(spacing=4)
        self.badge = make_label(f"{ICON['spotify']}  Spotify", "badge")
        head.pack_start(self.badge, True, True, 0)

        self.open_btn = self._icon_btn(ICON["open"], "Focus or launch Spotify", self.open_spotify, "ctl-btn dim")
        self.pin_btn = self._icon_btn(ICON["pin"], "Pin on desktop", self.toggle_pin, "ctl-btn dim")
        close_btn = self._icon_btn(ICON["close"], "Hide", self.hide_panel, "ctl-btn dim")
        for b in (self.open_btn, self.pin_btn, close_btn):
            head.pack_start(b, False, False, 0)
        card.pack_start(head, False, False, 0)

        # Main row: album art + track info + controls
        body = Gtk.Box(spacing=12)
        self.art = CoverArt()
        body.pack_start(self.art, False, False, 0)

        info = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=3)
        info.set_valign(Gtk.Align.CENTER)
        self.title_lbl = make_label("Nothing playing", "track-title", ellipsize=True)
        self.artist_lbl = make_label("Open Spotify to start listening", "track-sub", ellipsize=True)
        self.album_lbl = make_label("", "time-label", ellipsize=True)
        info.pack_start(self.title_lbl, False, False, 0)
        info.pack_start(self.artist_lbl, False, False, 0)
        info.pack_start(self.album_lbl, False, False, 0)
        body.pack_start(info, True, True, 0)
        card.pack_start(body, False, False, 0)

        # Progress slider + timestamps
        self.progress_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        self.slider = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 100, 1)
        self.slider.set_draw_value(False)
        hand_cursor(self.slider)
        self.slider.connect("button-press-event", lambda *_a: setattr(self, "seeking", True) or False)
        self.slider.connect("button-release-event", self._seek_released)
        self.progress_box.pack_start(self.slider, False, False, 0)

        times = Gtk.Box()
        self.elapsed_lbl = make_label("0:00", "time-label")
        self.total_lbl = make_label("0:00", "time-label")
        self.total_lbl.set_xalign(1.0)
        times.pack_start(self.elapsed_lbl, True, True, 0)
        times.pack_start(self.total_lbl, False, False, 0)
        self.progress_box.pack_start(times, False, False, 0)
        card.pack_start(self.progress_box, False, False, 0)

        # Playback controls
        self.controls = Gtk.Box(spacing=14)
        self.controls.set_halign(Gtk.Align.CENTER)
        self.prev_btn = self._icon_btn(ICON["prev"], "Previous", lambda: self._player_cmd("previous"), "ctl-btn")
        self.play_btn = self._icon_btn(ICON["play"], "Play / Pause", lambda: self._player_cmd("play-pause"), "play-btn")
        self.next_btn = self._icon_btn(ICON["next"], "Next", lambda: self._player_cmd("next"), "ctl-btn")
        for b in (self.prev_btn, self.play_btn, self.next_btn):
            self.controls.pack_start(b, False, False, 0)
        card.pack_start(self.controls, False, False, 0)

        # Fallback launch button when nothing is playing
        self.launch_btn = Gtk.Button(label="Launch Spotify")
        self.launch_btn.get_style_context().add_class("launch-btn")
        self.launch_btn.set_halign(Gtk.Align.CENTER)
        self.launch_btn.connect("clicked", lambda _b: self.open_spotify())
        hand_cursor(self.launch_btn)
        card.pack_start(self.launch_btn, False, False, 0)

        return card

    def _icon_btn(self, glyph: str, tip: str, callback, cls: str) -> Gtk.Button:
        btn = Gtk.Button(label=glyph)
        for c in cls.split():
            btn.get_style_context().add_class(c)
        btn.set_tooltip_text(tip)
        btn.connect("clicked", lambda _b: callback())
        hand_cursor(btn)
        return btn

    def _seek_released(self, *_args) -> bool:
        self.seeking = False
        if self.track_length > 0:
            pos = self.slider.get_value()
            threading.Thread(
                target=lambda: mpris.run_playerctl("position", f"{pos:.1f}", player=self.current_player),
                daemon=True,
            ).start()
        return False

    def _player_cmd(self, verb: str) -> None:
        def job():
            mpris.run_playerctl(verb, player=self.current_player)
            GLib.idle_add(self._refresh)
        threading.Thread(target=job, daemon=True).start()

    def open_spotify(self) -> None:
        def job():
            try:
                clients = json.loads(subprocess.check_output(["hyprctl", "clients", "-j"], text=True, timeout=2))
            except (OSError, ValueError, subprocess.SubprocessError):
                clients = []
            addr = next((c.get("address") for c in clients
                         if "spotify" in str(c.get("class") or "").casefold()), None)
            if addr:
                subprocess.Popen(["hyprctl", "dispatch", f'hl.dsp.focus({{ window = "address:{addr}" }})'],
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            elif shutil.which("spotify"):
                subprocess.Popen(["spotify"], start_new_session=True,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            elif shutil.which("gtk-launch"):
                subprocess.Popen(["gtk-launch", "spotify"], start_new_session=True,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        threading.Thread(target=job, daemon=True).start()

    def toggle_pin(self) -> None:
        self.pinned = not self.pinned
        PIN_STATE.parent.mkdir(parents=True, exist_ok=True)
        if self.pinned:
            PIN_STATE.touch()
        else:
            PIN_STATE.unlink(missing_ok=True)
        self._update_pin_button()

    def _update_pin_button(self) -> None:
        ctx = self.pin_btn.get_style_context()
        if self.pinned:
            ctx.add_class("pinned")
            ctx.remove_class("dim")
            self.pin_btn.set_tooltip_text("Pinned (click to unpin)")
        else:
            ctx.remove_class("pinned")
            ctx.add_class("dim")
            self.pin_btn.set_tooltip_text("Pin on desktop")

    def toggle(self) -> bool:
        if self.get_visible():
            self.hide_panel()
        else:
            self.show_panel()
        return True

    def hide_unless_pinned(self) -> bool:
        if self.get_visible() and not self.pinned:
            self.hide_panel()
        return True

    def show_panel(self) -> None:
        self.show()
        self._refresh()
        if self.poll_timer is None:
            self.poll_timer = GLib.timeout_add_seconds(1, self._refresh)

    def hide_panel(self) -> None:
        self.hide()
        if self.poll_timer is not None:
            GLib.source_remove(self.poll_timer)
            self.poll_timer = None

    def _refresh(self) -> bool:
        if not self.get_visible():
            return False
        threading.Thread(target=self._poll_worker, daemon=True).start()
        return True

    def _poll_worker(self) -> None:
        data = mpris.read_now_playing()
        art_path = None
        if data and data["art_url"] != self.current_art_url:
            art_path = mpris.resolve_art_path(data["art_url"])
        GLib.idle_add(self._apply_state, data, art_path)

    def _apply_state(self, data: dict | None, art_path: Path | None) -> bool:
        if not data:
            self.current_player = "spotify"
            self.current_art_url = ""
            self.track_length = 0.0
            self.badge.set_text(f"{ICON['spotify']}  Spotify")
            self.title_lbl.set_text("Nothing playing")
            self.artist_lbl.set_text("Open Spotify to start listening")
            self.album_lbl.set_visible(False)
            self.art.set_image(None)
            self.progress_box.set_visible(False)
            self.controls.set_visible(False)
            self.launch_btn.set_visible(True)
            self.resize(WIDTH, 1)
            return False

        self.current_player = data["player"]
        name = "Spotify" if data["player"] == "spotify" else data["player"].capitalize()
        self.badge.set_text(f"{ICON['spotify'] if data['player'] == 'spotify' else ICON['music']}  {name}")
        self.title_lbl.set_text(data["title"] or "Unknown track")
        self.artist_lbl.set_text(data["artist"] or "Unknown artist")
        self.album_lbl.set_text(data["album"])
        self.album_lbl.set_visible(bool(data["album"]))

        if data["art_url"] != self.current_art_url:
            self.current_art_url = data["art_url"]
            self.art.set_image(art_path)

        playing = data["status"] == "Playing"
        self.play_btn.set_label(ICON["pause"] if playing else ICON["play"])

        self.track_length = data["length"]
        has_len = self.track_length > 0
        self.progress_box.set_visible(has_len)
        if has_len and not self.seeking:
            self.slider.set_range(0, self.track_length)
            self.slider.set_value(data["position"])
            self.elapsed_lbl.set_text(mpris.format_time(data["position"]))
            self.total_lbl.set_text(mpris.format_time(self.track_length))

        self.controls.set_visible(True)
        self.launch_btn.set_visible(False)
        self.resize(WIDTH, 1)
        return False

    def load_css(self) -> None:
        screen = Gdk.Screen.get_default()
        base = Gtk.CssProvider()
        base.load_from_data((DEFAULT_THEME + CSS).encode())
        Gtk.StyleContext.add_provider_for_screen(screen, base, Gtk.STYLE_PROVIDER_PRIORITY_USER)
        self.theme = Gtk.CssProvider()
        self._load_theme()
        Gtk.StyleContext.add_provider_for_screen(screen, self.theme, Gtk.STYLE_PROVIDER_PRIORITY_USER + 1)
        self.monitor = Gio.File.new_for_path(str(THEME)).monitor_file(Gio.FileMonitorFlags.WATCH_MOVES, None)
        self.monitor.connect("changed", lambda *_a: self._load_theme())

    def _load_theme(self) -> None:
        try:
            self.theme.load_from_path(str(THEME))
        except GLib.Error:
            self.theme.load_from_data(b"")


def main() -> int:
    lock = open(LOCK, "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return 0

    card = SpotifyCard()
    card.load_css()
    card.connect("delete-event", lambda *_a: True)

    GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, signal.SIGUSR1, card.toggle)
    GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, signal.SIGUSR2, card.hide_unless_pinned)

    READY.touch()
    if card.pinned:
        card.show_panel()

    try:
        Gtk.main()
    finally:
        READY.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
