#!/usr/bin/env bash
# Waybar update indicator: pending official (checkupdates), AUR (paru) and Flatpak updates, and new hyprdots commits
# (what hyprupdate / update.sh would bring in).
# Prints JSON for waybar; always shows the icon. Class: "updated" (0), "pending" (1-49, orange), "critical" (50+, red),
# "hyprdots" (purple: a hyprdots update is waiting, whatever else is).
#
# Waybar runs this once per bar, so with two monitors two copies start at the same moment.
# checkupdates uses one shared database, so a second simultaneous run came back empty and the
# bars showed different numbers. Now only one check runs at a time and every bar reads the same
# result for a few seconds. If a source fails, the last good number for it is kept.

TTL=20   # seconds a result is shared between bars; a refresh after an update is always newer than this
dir="${XDG_RUNTIME_DIR:-/tmp}/waybar-updates-$UID"
mkdir -p "$dir" && chmod 700 "$dir"
state="$dir/state"                  # "epoch official aur flatpak dots"; a ? means that source has never been read
exec 9>"$dir/lock"
flock 9                             # the second bar waits here, then reuses the first bar's result

# New commits on the branch update.sh follows (the saved .update-branch, or main). The fetch only moves git's copy of
# the remote branch: your files are not touched. Offline it counts against the last fetch, so a finished update still
# reads 0. Prints nothing when it cannot tell (not a git checkout, never fetched).
dots_behind() {
    local repo branch
    repo="$(readlink -f "$HOME/.config/hypr" 2>/dev/null)/../.."
    git -C "$repo" rev-parse --git-dir >/dev/null 2>&1 || return 0
    branch="$(cat "$repo/.update-branch" 2>/dev/null)"
    branch="${branch:-main}"
    GIT_TERMINAL_PROMPT=0 timeout 30 git -C "$repo" fetch --quiet origin "$branch" >/dev/null 2>&1
    git -C "$repo" rev-list --count "HEAD..refs/remotes/origin/$branch" 2>/dev/null
}

stamp=0 official="?" aur="?" flat="?" dots="?"
[[ -r "$state" ]] && read -r stamp official aur flat dots < "$state"
dots="${dots:-?}"                   # a state file from before hyprdots was counted
now=$(date +%s)

if (( now - ${stamp:-0} >= TTL )); then
    out=$(checkupdates 2>/dev/null); rc=$?
    case $rc in                     # 0 = updates found, 2 = none, anything else = the check itself failed
        0) official=$(grep -c . <<<"$out") ;;
        2) official=0 ;;
    esac
    out=$(paru -Qua 2>/dev/null); rc=$?
    case $rc in 0) aur=$(grep -c . <<<"$out") ;; 1) aur=0 ;; esac   # paru -Qua exits 1 when nothing is pending
    out=$(flatpak remote-ls --updates 2>/dev/null); rc=$?
    (( rc == 0 )) && flat=$(grep -c . <<<"$out")
    out=$(dots_behind)
    [[ "$out" =~ ^[0-9]+$ ]] && dots=$out
    printf '%s %s %s %s %s\n' "$now" "$official" "$aur" "$flat" "$dots" > "$state.tmp" && mv "$state.tmp" "$state"
fi

total=0 unknown=""
for n in "$official" "$aur" "$flat"; do
    if [[ "$n" =~ ^[0-9]+$ ]]; then total=$((total + n)); else unknown=" ?"; fi
done
# Hyprdots is counted on its own: offline it cannot be read, and that alone should not put a ? on the bar
[[ "$dots" =~ ^[0-9]+$ ]] || dots=0

if [[ "$total" -eq 0 && "$dots" -eq 0 && -z "$unknown" ]]; then
    printf '{"text": "󰏔", "class": "updated", "tooltip": "System is up to date"}\n'
else
    class="pending"
    [[ "$total" -ge 50 ]] && class="critical"
    (( dots > 0 )) && class="hyprdots"   # a hyprdots update can bring new packages too, so it shows first
    text="󰏔 $total$unknown"
    [[ "$total" -eq 0 && -z "$unknown" ]] && text="󰏔"   # only hyprdots: the colour says it
    printf '{"text": "%s", "class": "%s", "tooltip": "Hyprdots: %s new\\nOfficial: %s\\nAUR: %s\\nFlatpak: %s\\n\\nClick to update"}\n' \
        "$text" "$class" "$dots" "$official" "$aur" "$flat"
fi
