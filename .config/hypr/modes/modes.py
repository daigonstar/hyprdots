#!/usr/bin/env python3
"""Desktop modes: one switch for several things at once. The quick tray's Desktop mode tile steps through them.

    Everyday   game mode off, notifications on, the bar shown (and what each other mode changed put back)
    Gaming     game mode on (no animations, blur, gaps or wallpaper), do not disturb on
    Work       notifications on, and your work apps started
    Focus      do not disturb on, the bar hidden

Each can be changed, and given apps to start and a wallpaper, in user_settings.toml (or .local):

    [modes.gaming]
    apps = ["steam"]           # started when the mode comes on, unless already running
    [modes.work]
    apps = ["thunderbird", "obsidian"]
    wallpaper = "~/Pictures/wallpapers/desk.png"
    [modes.focus]
    bar = true                 # keep the bar in Focus

    modes.py                   print the mode it is in
    modes.py set gaming        switch to a mode
    modes.py next              the next one (what the tray tile does)
    modes.py list              the modes, one per line: name and label

What the desktop is like now is read, not remembered, so switching from anywhere (game mode's own tile, swaync) is
taken into account. Only the current mode's name, and whether this hid the bar, are kept, in
~/.local/state/hyprdots/mode.json."""

from __future__ import annotations

import json
import os
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

HYPR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HYPR / "assistant"))
STATE = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state") / "hyprdots" / "mode.json"
SCRIPTS = HYPR / "scripts"

ORDER = ["normal", "gaming", "work", "focus"]
DEFAULTS = {
    "normal": {"label": "Everyday", "game": False, "dnd": False, "bar": True, "apps": [], "wallpaper": ""},
    "gaming": {"label": "Gaming", "game": True, "dnd": True, "bar": True, "apps": [], "wallpaper": ""},
    "work": {"label": "Work", "game": False, "dnd": False, "bar": True, "apps": [], "wallpaper": ""},
    "focus": {"label": "Focus", "game": False, "dnd": True, "bar": False, "apps": [], "wallpaper": ""},
}


def modes(user: dict | None = None) -> dict:
    """The built-in modes with [modes.<name>] from the settings laid over them. Wrong types are ignored."""
    if user is None:
        try:
            import usersettings
            user = usersettings._load_all().get("modes", {})
        except Exception:  # noqa: BLE001 - a broken settings file must not stop the switch
            user = {}
    out = {name: dict(values) for name, values in DEFAULTS.items()}
    for name, values in (user or {}).items():
        if name not in out or not isinstance(values, dict):
            continue
        for key, value in values.items():
            default = DEFAULTS[name].get(key)
            if key == "apps" and isinstance(value, list) and all(isinstance(a, str) for a in value):
                out[name]["apps"] = value
            elif key != "apps" and default is not None and type(value) is type(default):
                out[name][key] = value
    return out


def plan(now: dict, want: dict) -> list[tuple]:
    """What to do to get from the desktop as it is (`now`: game, dnd, bar_hidden_by_us) to the mode `want`. Pure, so
    it can be tested: returns steps such as ("game", True) or ("app", "steam")."""
    steps = []
    if now.get("game") != want["game"]:
        steps.append(("game", want["game"]))
    if now.get("dnd") != want["dnd"]:
        steps.append(("dnd", want["dnd"]))
    hidden = bool(now.get("bar_hidden"))
    if hidden == want["bar"]:  # hidden and wanted, or shown and not wanted
        steps.append(("bar", want["bar"]))
    if want.get("wallpaper"):
        steps.append(("wallpaper", os.path.expanduser(want["wallpaper"])))
    steps.extend(("app", app) for app in want.get("apps", []))
    return steps


def next_mode(current: str) -> str:
    return ORDER[(ORDER.index(current) + 1) % len(ORDER)] if current in ORDER else ORDER[1]


# ---- the desktop ----------------------------------------------------------------------------------------------------
def run(*cmd: str) -> str:
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=10).stdout
    except (OSError, subprocess.TimeoutExpired):
        return ""


def load_state() -> dict:
    try:
        state = json.loads(STATE.read_text())
        return state if isinstance(state, dict) else {}
    except (OSError, ValueError):
        return {}


def save_state(state: dict) -> None:
    STATE.parent.mkdir(parents=True, exist_ok=True)
    tmp = STATE.with_suffix(".json.new")
    tmp.write_text(json.dumps(state) + "\n")
    tmp.replace(STATE)


def desktop_now(state: dict) -> dict:
    game = (run("hyprctl", "getoption", "animations:enabled").split() + ["", "true"])[1] == "false"
    dnd = run("swaync-client", "-D").strip() == "true"
    return {"game": game, "dnd": dnd, "bar_hidden": state.get("bar_hidden", False)}


def already_running(command: str) -> bool:
    words = shlex.split(command)
    if not words:
        return True
    name = os.path.basename(words[0])[:15]  # pgrep matches the kernel's 15-character process name
    return subprocess.run(["pgrep", "-u", str(os.getuid()), "-x", name], capture_output=True).returncode == 0


def apply(step: tuple, state: dict) -> None:
    kind, value = step
    if kind == "game":
        run("bash", str(SCRIPTS / "gamemode.sh"))  # it toggles, and the plan only asks when it differs
    elif kind == "dnd":
        run("swaync-client", "-dn" if value else "-df")
    elif kind == "bar":
        run("pkill", "-SIGUSR1", "-x", "waybar")  # waybar shows or hides itself on SIGUSR1
        state["bar_hidden"] = not value
    elif kind == "wallpaper" and Path(value).is_file():
        run(str(Path.home() / ".config/rofi/wallpaper/wallpaper.sh"), "--apply", value)
    elif kind == "app" and not already_running(value):
        subprocess.Popen(["sh", "-c", value], start_new_session=True, stdin=subprocess.DEVNULL,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def switch(name: str) -> str:
    all_modes = modes()
    if name not in all_modes:
        raise SystemExit(f"modes: no mode called {name!r} (try: {', '.join(ORDER)})")
    state = load_state()
    for step in plan(desktop_now(state), all_modes[name]):
        apply(step, state)
    state["mode"] = name
    save_state(state)
    label = all_modes[name]["label"]
    if shutil.which("notify-send"):
        run("notify-send", "-a", "Desktop mode", "-t", "2000", "-h", "string:x-canonical-private-synchronous:mode",
            f"{label} mode", describe(all_modes[name]))
    return label


def describe(mode: dict) -> str:
    parts = ["game mode on" if mode["game"] else "", "do not disturb" if mode["dnd"] else "",
             "" if mode["bar"] else "bar hidden", f"starting {', '.join(mode['apps'])}" if mode["apps"] else ""]
    return ", ".join(p for p in parts if p).capitalize() or "Everything as usual"


def current() -> str:
    name = load_state().get("mode", "normal")
    return name if name in ORDER else "normal"


def main(argv: list[str]) -> int:
    command = argv[1] if len(argv) > 1 else "current"
    if command == "set" and len(argv) > 2:
        print(switch(argv[2]))
    elif command == "next":
        print(switch(next_mode(current())))
    elif command == "list":
        for name, mode in modes().items():
            print(f"{name}\t{mode['label']}")
    elif command == "current":
        print(current())
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
