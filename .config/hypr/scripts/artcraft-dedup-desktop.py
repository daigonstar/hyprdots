#!/usr/bin/env python3
"""Hide duplicate AppImageLauncher .desktop entries for ArtCraft apps.

ArtCraft Launcher installs AppImages into ~/Applications and writes its own
clean .desktop file (X-ArtCraft-Launcher=true). AppImageLauncher's daemon
watches ~/Applications and creates a second appimagekit_*.desktop entry with
the version number in Name=.

Instead of deleting the appimagekit_*.desktop file (which causes
AppImageLauncher to recreate it on launch or daemon restart), this script
marks it with NoDisplay=true so launchers ignore it while AppImageLauncher
still considers the AppImage integrated.
"""

from pathlib import Path
import re
import time

APPS_DIR = Path.home() / ".local" / "share" / "applications"


def parse_desktop_entry(text: str) -> dict[str, str]:
    fields: dict[str, str] = {}
    in_entry = False
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if stripped.startswith("["):
            in_entry = stripped == "[Desktop Entry]"
            continue
        if in_entry and "=" in stripped:
            key, val = stripped.split("=", 1)
            fields[key.strip()] = val.strip()
    return fields


def extract_exec_path(exec_val: str) -> str:
    if not exec_val:
        return ""
    m = re.match(r'^"([^"]+)"|^(\S+)', exec_val.strip())
    return (m.group(1) or m.group(2) or "") if m else ""


def add_no_display(path: Path) -> bool:
    text = path.read_text(encoding="utf-8", errors="replace")
    fields = parse_desktop_entry(text)
    if fields.get("NoDisplay", "").lower() == "true":
        return False

    lines = text.splitlines(keepends=True)
    out: list[str] = []
    inserted = False
    in_entry = False
    for line in lines:
        stripped = line.strip()
        if stripped == "[Desktop Entry]":
            in_entry = True
            out.append(line)
            continue
        if in_entry and stripped.startswith("["):
            if not inserted:
                out.append("NoDisplay=true\n")
                inserted = True
            in_entry = False
        if in_entry and re.match(r"^\s*NoDisplay\s*=", line):
            out.append("NoDisplay=true\n")
            inserted = True
            continue
        out.append(line)

    if in_entry and not inserted:
        if out and not out[-1].endswith("\n"):
            out[-1] += "\n"
        out.append("NoDisplay=true\n")
        inserted = True

    if inserted:
        path.write_text("".join(out), encoding="utf-8")
        return True
    return False


def main() -> None:
    if not APPS_DIR.is_dir():
        return

    # Brief pause so appimagelauncherd finishes writing new .desktop files
    time.sleep(0.2)

    artcraft_wm_classes: set[str] = set()
    artcraft_icons: set[str] = set()
    artcraft_execs: set[str] = set()

    for p in APPS_DIR.glob("*.desktop"):
        if p.name.startswith("appimagekit_"):
            continue
        try:
            text = p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        fields = parse_desktop_entry(text)
        if fields.get("X-ArtCraft-Launcher", "").lower() == "true":
            if wm := fields.get("StartupWMClass"):
                artcraft_wm_classes.add(wm)
            if icon := fields.get("Icon"):
                artcraft_icons.add(icon)
            if exe := extract_exec_path(fields.get("Exec", "")):
                artcraft_execs.add(exe)

    for p in APPS_DIR.glob("appimagekit_*.desktop"):
        try:
            text = p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        fields = parse_desktop_entry(text)
        if not fields:
            continue

        wm = fields.get("StartupWMClass", "")
        old_icon = fields.get("X-AppImage-Old-Icon", "")
        exe = extract_exec_path(fields.get("Exec", ""))
        try_exe = fields.get("TryExec", "")

        is_artcraft = (
            wm in artcraft_wm_classes
            or old_icon in artcraft_icons
            or exe in artcraft_execs
            or try_exe in artcraft_execs
            or (wm.startswith("ai.storyteller.") and wm != "ai.storyteller.artcraft-launcher")
            or (old_icon.startswith("ai.storyteller.") and old_icon != "ai.storyteller.artcraft-launcher")
        )

        if is_artcraft:
            add_no_display(p)


if __name__ == "__main__":
    main()
