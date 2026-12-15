#!/usr/bin/env bash
# Keeps the clipboard history (clipvault), started once at login from autostart.lua.
#
# - Nothing copied while a password manager has focus is kept. clipvault already skips copies an app marks as secret
#   (KeePassXC does); this also covers ones that do not, such as the Bitwarden app.
# - Entries are forgotten after 14 days (clipvault's default, said here so it is plain), at most 1000 of them.
# - Pictures are kept as pictures: browsers offer a copied image as HTML first, so a second watcher asks for the image.
#   The HTML wrapper browsers send with it (it starts <meta http-equiv=) is not kept, so the list shows the picture once.
#
# Settings: CLIPVAULT_MAX_AGE (e.g. 7d) and CLIPVAULT_MAX_ENTRIES in the environment win over these.
set -u

secret_windows='(?i)(bitwarden|keepassxc|1password|proton pass|enpass|kwalletmanager|seahorse|passwords and keys)'
store=(clipvault store
    --max-entry-age "${CLIPVAULT_MAX_AGE:-14d}"
    --max-entries "${CLIPVAULT_MAX_ENTRIES:-1000}"
    --window-ignore-pattern "$secret_windows"
    --ignore-pattern '^<meta http-equiv=')

# A second login (Hyprland restarted) must not double the watchers
pkill -u "$USER" -f '^wl-paste (--type image )?--watch clipvault store' 2>/dev/null

wl-paste --watch "${store[@]}" &
wl-paste --type image --watch "${store[@]}" &
wait
