#!/usr/bin/env bash
# Builds the clipboard history window (clipboard/rs) into ~/.local/lib/hyprdots/hyprdots-clipboard, only when its source
# has changed since the last build. The installer and update.sh run this. clipboard/clipboard.sh (Super+Ctrl+C) runs
# that binary when it is there and a rofi list when it is not, so a failed or skipped build still leaves a history.
#   build.sh            build if the source changed, or the binary no longer runs (after a GTK update, say)
#   build.sh --force    build anyway
#   build.sh --remove   remove the binary, so Super+Ctrl+C goes back to the rofi list
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
src="$here/rs"
dest="${HYPRDOTS_LIB:-$HOME/.local/lib/hyprdots}"
bin="$dest/hyprdots-clipboard"
stamp="$bin.source"
target="${XDG_CACHE_HOME:-$HOME/.cache}/hyprdots/clipboard-target"  # outside the repo, so updates never see it

if [[ "${1:-}" == --remove ]]; then
    rm -f "$bin" "$stamp"
    echo "Removed $bin: Super+Ctrl+C uses the rofi list again"
    exit 0
fi

source_hash() {
    (cd "$src" && find Cargo.toml Cargo.lock src ../../common/rs/Cargo.toml ../../common/rs/src -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1)
}
hash="$(source_hash)"
if [[ "${1:-}" != --force && -x "$bin" && "$(cat "$stamp" 2>/dev/null)" == "$hash" ]] && "$bin" --version >/dev/null 2>&1; then
    echo "Clipboard history (Rust) is up to date"
    exit 0
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo is not installed, so Super+Ctrl+C stays on the rofi list (install rust, then run $0)" >&2
    exit 1
fi
echo "Building the clipboard history window (Rust); the first build takes a few minutes..."
start=$SECONDS
if ! CARGO_TARGET_DIR="$target" cargo build --release --locked --quiet --manifest-path "$src/Cargo.toml"; then
    echo "Could not build the clipboard history window. Super+Ctrl+C keeps using $([[ -x "$bin" ]] && echo "the last build" || echo "the rofi list")" >&2
    exit 1
fi
mkdir -p "$dest"
# Next to the old one, then moved over it: a running copy keeps its file
install -m755 "$target/release/hyprdots-clipboard" "$bin.new" && mv -f "$bin.new" "$bin" || exit 1
echo "$hash" > "$stamp"
echo "Built the clipboard history window in $((SECONDS - start)) s: $bin"
