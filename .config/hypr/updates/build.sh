#!/usr/bin/env bash
# Builds the Updates window (updates/rs) into ~/.local/lib/hyprdots/hyprdots-updates, only when its source has changed since
# the last build. The installer and update.sh run this. updates/updates.sh (the bar's update icon) runs that binary when it
# is there and runs the update in a terminal when it is not, so a failed or skipped build still leaves a way to update.
#   build.sh            build if the source changed, or the binary no longer runs (after a GTK update, say)
#   build.sh --force    build anyway
#   build.sh --remove   remove the binary, so the update icon goes back to opening a terminal
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
src="$here/rs"
dest="${HYPRDOTS_LIB:-$HOME/.local/lib/hyprdots}"
bin="$dest/hyprdots-updates"
stamp="$bin.source"
target="${XDG_CACHE_HOME:-$HOME/.cache}/hyprdots/updates-target"  # outside the repo, so updates never see it

if [[ "${1:-}" == --remove ]]; then
    rm -f "$bin" "$stamp"
    echo "Removed $bin: the update icon opens a terminal again"
    exit 0
fi

source_hash() {
    (cd "$src" && find Cargo.toml Cargo.lock src ../../common/rs/Cargo.toml ../../common/rs/src -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1)
}
hash="$(source_hash)"
if [[ "${1:-}" != --force && -x "$bin" && "$(cat "$stamp" 2>/dev/null)" == "$hash" ]] && "$bin" --version >/dev/null 2>&1; then
    echo "Updates window (Rust) is up to date"
    exit 0
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo is not installed, so the update icon keeps opening a terminal (install rust, then run $0)" >&2
    exit 1
fi
echo "Building the Updates window (Rust); the first build takes a few minutes..."
start=$SECONDS
if ! CARGO_TARGET_DIR="$target" cargo build --release --locked --quiet --manifest-path "$src/Cargo.toml"; then
    echo "Could not build the Updates window. The update icon keeps using $([[ -x "$bin" ]] && echo "the last build" || echo "a terminal")" >&2
    exit 1
fi
mkdir -p "$dest"
# Next to the old one, then moved over it: a running copy keeps its file
install -m755 "$target/release/hyprdots-updates" "$bin.new" && mv -f "$bin.new" "$bin" || exit 1
echo "$hash" > "$stamp"
echo "Built the Updates window in $((SECONDS - start)) s: $bin"
