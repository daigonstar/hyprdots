"""File types page: which app opens each kind of file. Written straight to ~/.config/mimeapps.list."""

from __future__ import annotations

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gio, Gtk  # noqa: E402

from .. import mimeapps  # noqa: E402
from ..schema import PAGE_INTRO  # noqa: E402
from . import ui  # noqa: E402

_APPS: dict | None = None  # installed apps, read once per window (Refresh reads them again)


def apps() -> dict:
    global _APPS
    if _APPS is None:
        _APPS = mimeapps.installed_apps()
    return _APPS


def app_icon(app_id: str | None) -> Gtk.Image:
    icon = None
    if app_id:
        try:
            info = Gio.DesktopAppInfo.new(app_id)
            icon = info.get_icon() if info else None
        except TypeError:
            icon = None
    image = Gtk.Image.new_from_gicon(icon) if icon else Gtk.Image(icon_name="application-x-executable-symbolic")
    image.set_pixel_size(28)
    return image


def _subtitle(subtitle: str, mixed: bool) -> str:
    return subtitle + ("  ·  some of these types use another app" if mixed else "")


def chooser_row(win, title: str, subtitle: str, mimes: list[str]) -> Adw.ActionRow:
    installed = apps()
    main, mixed = mimeapps.category_state(mimes, installed)
    row = Adw.ActionRow(title=title, subtitle=_subtitle(subtitle, mixed), use_markup=False)
    icon_holder = [app_icon(main)]
    row.add_prefix(icon_holder[0])
    if not mimeapps.candidates(mimes, installed) and main is None:
        row.add_suffix(Gtk.Label(label="No installed app can open these", css_classes=["dim-label"]))
        return row
    ids, names, selected = mimeapps.choices(mimes, installed, main)
    model = Gtk.StringList.new(names)
    drop = Gtk.DropDown(model=model, valign=Gtk.Align.CENTER, enable_search=len(names) > 12)
    drop.set_expression(Gtk.PropertyExpression.new(Gtk.StringObject, None, "string"))
    drop.set_selected(selected)
    current = [main]  # what is set now: tidying the list below moves the selection, which is not a new pick

    def picked(d, _p):
        app_id = ids[d.get_selected()]
        if app_id is None or app_id == current[0]:
            return
        ok, why = mimeapps.set_default(app_id, mimes)
        if not ok:
            win.toast(why)
            return
        current[0] = app_id
        win.toast(f"{title} now open with {installed[app_id]['name']}.")
        row.remove(icon_holder[0])
        icon_holder[0] = app_icon(app_id)
        row.add_prefix(icon_holder[0])
        if ids[0] is None:  # something is chosen now, so "Nothing chosen" goes
            ids.pop(0)
            model.remove(0)
            d.set_selected(ids.index(app_id))
        row.set_subtitle(_subtitle(subtitle, mimeapps.category_state(mimes, installed)[1]))
    drop.connect("notify::selected", picked)
    row.add_suffix(drop)
    return row


def broken_row(title: str, error: Exception) -> Adw.ActionRow:
    """Stands in for a row that could not be built, so one odd entry cannot take the whole page down."""
    row = Adw.ActionRow(title=title, subtitle=f"Could not read the current choice: {error}", use_markup=False)
    row.add_prefix(Gtk.Image(icon_name="dialog-warning-symbolic"))
    return row


def build(win) -> Gtk.Widget:
    scroller, column = ui.page_box(PAGE_INTRO["File types"])
    group = Adw.PreferencesGroup(title="Opens with")
    refresh = Gtk.Button(icon_name="view-refresh-symbolic", css_classes=["flat"], tooltip_text="Look for newly installed apps")

    def reread(_b):
        global _APPS
        _APPS = None
        win.refresh()
    refresh.connect("clicked", reread)
    group.set_header_suffix(refresh)
    for label, what, mimes in mimeapps.CATEGORIES:
        try:
            group.add(chooser_row(win, label, what, mimes))
        except Exception as e:  # noqa: BLE001 - show the problem on its row, keep the rest of the page
            group.add(broken_row(label, e))
    column.append(group)

    other = Adw.PreferencesGroup(title="Something else")
    button = Adw.ButtonRow(title="Choose the app for another file type…", start_icon_name="list-add-symbolic")

    def ask_type(_r):
        def got(text):
            mime = mimeapps.resolve_type(text)
            if not mimeapps.candidates([mime], apps()):
                raise ValueError(f"No installed app says it can open {mime}.")
            dialog = Adw.Dialog(title=mime, content_width=520)
            view = Adw.ToolbarView()
            view.add_top_bar(Adw.HeaderBar())
            box = Adw.PreferencesGroup(margin_top=12, margin_bottom=18, margin_start=18, margin_end=18)
            box.add(chooser_row(win, mime, "Pick the app below", [mime]))
            view.set_content(box)
            dialog.set_child(view)
            dialog.present(win)
        ui.ask(win, "File ending or type", got, [("For example .mkv, .epub or application/pdf", "")])
    button.connect("activated", ask_type)
    other.add(button)
    column.append(other)
    return scroller
