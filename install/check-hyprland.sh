#!/usr/bin/env bash
# Checks that the installed Hyprland can read this config. Since 0.55 the config is Lua (hypr/hyprland.lua), and 0.57
# no longer reads hyprland.conf at all, so an older Hyprland starts with none of these settings: no keybinds, no bar.
# The installer and update.sh run this after installing packages. Exit 0 when it is new enough (or not installed yet,
# as in a dry run), 1 with a message when it is too old.
#   check-hyprland.sh            check the installed Hyprland
#   check-hyprland.sh 0.54.2     check this version instead (for tests)
set -uo pipefail
NEED=0.55

version="${1:-}"
if [[ -z "$version" ]]; then
    command -v Hyprland >/dev/null 2>&1 || exit 0
    # "Hyprland 0.57.1 built from branch ..." (the -git packages add more after the number)
    version="$(Hyprland --version 2>/dev/null | sed -nE 's/^Hyprland v?([0-9]+\.[0-9]+(\.[0-9]+)?).*/\1/p' | head -1)"
    [[ -n "$version" ]] || exit 0
fi

if [[ "$(printf '%s\n%s\n' "$NEED" "$version" | sort -V | head -1)" != "$NEED" ]]; then
    echo "Hyprland $version is too old for these dots: they need $NEED or newer (the config is Lua since 0.55)." >&2
    echo "Update it with: sudo pacman -Syu hyprland" >&2
    exit 1
fi
exit 0
