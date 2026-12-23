#!/usr/bin/env bash
# The Updates window (the update icon on the bar): what is waiting, Update now or Schedule, a progress bar while it runs
# and a Terminal drop-down onto the update itself. The Rust build (updates/build.sh) when it is installed; without it the
# update runs in a terminal, as the icon did before.
#   updates.sh           open the window, or bring the open one forward
#   updates.sh --start   open it and install the updates (what a scheduled update runs)
bin="${HYPRDOTS_LIB:-$HOME/.local/lib/hyprdots}/hyprdots-updates"
if [[ -x "$bin" ]]; then
    exec env -u LD_PRELOAD "$bin" "$@"
fi
# Hyprdots first (update.sh, as the window does), then the packages
exec ghostty -e bash -c 'bash "$(readlink -f ~/.config/hypr)/../../update.sh" origin main; paru -Syu && flatpak update; pkill -RTMIN+8 waybar; read -rp "Done. Press Enter to close."'
