#!/usr/bin/env bash
# Clipboard history (Super+Ctrl+C): what you copied, pictures too. Enter pastes it into the window you were in. Running
# it again while it is open closes it. The Rust window (hypr/clipboard, built by clipboard/build.sh) when it is
# installed, a rofi list otherwise. HYPRDOTS_CLIPBOARD=rofi picks the rofi list anyway.
window="${HYPRDOTS_LIB:-$HOME/.local/lib/hyprdots}/hyprdots-clipboard"
shim=/usr/lib/libgtk4-layer-shell.so

if [[ "${HYPRDOTS_CLIPBOARD:-}" != rofi && -x "$window" && -e "$shim" ]]; then
    pkill -x hyprdots-clipboard && exit 0
    # gtk4-layer-shell has to be loaded before GTK itself, hence the preload
    LD_PRELOAD="$shim${LD_PRELOAD:+:$LD_PRELOAD}" exec "$window"
fi

if ! command -v clipvault >/dev/null || ! command -v rofi >/dev/null; then
    notify-send "Clipboard history" "Needs clipvault and rofi, or run ~/.config/hypr/clipboard/build.sh"
    exit 1
fi
pkill -x rofi && exit 0
clipvault list | rofi -dmenu -display-columns 2 -p "Clipboard" | clipvault get | wl-copy
