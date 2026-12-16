# Rust: progress

## Policy (decided 2026-11-12)

**New features are written in Rust. Existing Python stays Python.** The full migration in
`docs/rust-migration-plan.md` is shelved: it would cost months and fix none of the gaps in `AUDIT.md`. An existing
Python program is ported only for a measured reason, such as slow start-up, running as root or crashes.

How a new Rust program fits in, following Notes (`.config/hypr/notes/rs`):

- gtk4-rs + gtk4-layer-shell, the same as the notes window and the Python overlays, so it looks and behaves like them.
- Colours, font, paths and pasting come from the shared crate `.config/hypr/common/rs` (`hyprdots-common`), so a fix
  reaches every window. Add it as a path dependency, and add its folder to `build.sh`'s source hash.
- A `build.sh` builds it into `~/.local/lib/hyprdots/` when its source changes. The installer and `update.sh` run it.
- The launch script falls back to the tool it replaces when the binary is missing, so a failed build never leaves a
  keybind dead.
- The keybind keeps its id in `keybinds.lua`, so a custom combo from Settings still works.
- Tests run in CI like `notes-rust`. Any Python logic it shares (settings, theme) gets a parity test.

## Features

| Feature | Replaces | Bind (id) | Status |
|---|---|---|---|
| Emoji picker | rofimoji + wtype (`scripts/emoji.sh`) | `SUPER + period` (`emoji`) | **Built** (`.config/hypr/emoji`). 15 tests, CI job `emoji-rust`. Checked on the desktop: opens, themed, search, arrow keys, Escape, toggle. Checked: a pick reaches the clipboard and pastes into the Claude app. Not yet checked by hand: typing into a terminal, Shift+Enter copy, touch mode |
| Updates window | `ghostty -e paru -Syu && flatpak update` (bar's update icon) | waybar `custom/updates` click | **Built** (`.config/hypr/updates`). 17 tests, CI job `updates-rust`. Checked on the desktop with stubbed sudo/paru/flatpak: list, password prompt opens the terminal, progress through pacman, AUR build and Flatpak, restart button after a kernel. Not yet checked by hand: a real update, Schedule pop-over, a timer firing, touch mode |
| Clipboard history window | `clipvault list \| rofi -dmenu` | `SUPER + CTRL + C` (`clipboard`) | **Built** (`.config/hypr/clipboard`). Text and pictures (thumbnails), search, pins kept outside clipvault so they never expire, Delete removes, pastes like the emoji picker. 9 tests, CI job `clipboard-rust`. Checked in a virtual X screen: list, thumbnails, search, pinning. Not yet checked by hand on Hyprland: paste into apps and terminals, touch mode |

## Log

- 2026-11-12: Phase 0 inventory (`docs/INVENTORY.md`), baseline (884 Python + 44 Rust tests pass), settings
  characterisation tests. Then the full migration was shelved for the policy above.
- 2026-11-12: emoji picker in Rust (gtk4-rs + layer-shell). `scripts/emoji.sh` prefers it and falls back to rofimoji;
  installer and `update.sh` run `emoji/build.sh`.
- 2026-12-05: Updates window in Rust (gtk4-rs + vte4, a normal window, not layer-shell). Lists checkupdates, paru -Qua and
  Flatpak; Update now runs `sudo pacman -Syu --noconfirm`, then `paru -Sua` (its questions left on), then
  `flatpak update -y` in a pty shown in a Terminal drop-down, read for the progress bar. Schedule is a one-off user
  timer in ~/.local/share/systemd/user that opens the window with `--start`. `updates/updates.sh` falls back to the old
  terminal command; installer and `update.sh` run `updates/build.sh`.
- 2026-12-15: shared crate `common/rs` (theme, paths, paste) for every Rust window. Clipboard history window in Rust
  (gtk4-rs + layer-shell) over clipvault: text and picture thumbnails, search, pins in
  ~/.local/state/hyprdots/clipboard, Delete removes. `clipboard/clipboard.sh` falls back to the rofi list; installer and
  `update.sh` run `clipboard/build.sh`. clipvault is now started by `scripts/clipboard-watch.sh`, which also keeps
  pictures and skips password managers.
- 2026-12-15: emoji picker extras: Kaomoji and Text symbols tabs (`emoji/rs/data/extras.tsv`, kept by hand; kaomoji show
  three to a row), Ctrl+Enter or Ctrl+click collects several to put in at once, Ctrl+K makes the typed word an emoji's
  own shortcut, Ctrl+Shift+T gives one emoji its own skin tone, and the footer shows each emoji's :short_code:. The
  data was already at Emoji 17.
