#!/usr/bin/env bash
# Opens or closes the bottom-left Spotify card (Super+M). Runs as a service (hyprdots-spotify) so it opens at once.
dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
signal_it() { pkill -USR1 -f '[h]ypr/spotify/spotify_card\.py'; }
signal_it && exit 0

if systemctl --user cat hyprdots-spotify.service >/dev/null 2>&1; then
    systemctl --user start hyprdots-spotify.service
else
    setsid python3 "$dir/spotify_card.py" >/dev/null 2>&1 </dev/null &
fi

for _ in $(seq 50); do
    [[ -e "${XDG_RUNTIME_DIR:-/tmp}/hyprdots-spotify.ready" ]] && signal_it && exit 0
    sleep 0.1
done
notify-send -a Spotify "Spotify card did not start" "See: journalctl --user -u hyprdots-spotify"
