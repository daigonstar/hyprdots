"""MPRIS metadata and album-art helpers for the desktop Spotify card."""

from __future__ import annotations

import hashlib
import os
import subprocess
import urllib.request
from pathlib import Path

CACHE_DIR = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "hyprdots-spotify"
FIELD_SEP = "\x1f"
FORMAT = FIELD_SEP.join((
    "{{playerName}}",
    "{{status}}",
    "{{artist}}",
    "{{title}}",
    "{{album}}",
    "{{mpris:artUrl}}",
    "{{mpris:length}}",
    "{{position}}",
))


def run_playerctl(*args: str, player: str | None = None, timeout: float = 2.0) -> str:
    cmd = ["playerctl"]
    if player:
        cmd.extend(["-p", player])
    cmd.extend(args)
    try:
        out = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return out.stdout.strip() if out.returncode == 0 else ""


def format_time(seconds: float) -> str:
    total = max(0, int(seconds))
    mins, secs = divmod(total, 60)
    hours, mins = divmod(mins, 60)
    return f"{hours}:{mins:02d}:{secs:02d}" if hours else f"{mins}:{secs:02d}"


def parse_metadata(raw: str) -> dict | None:
    """Parse one `playerctl metadata --format` line into a clean track dict."""
    if not raw:
        return None
    parts = raw.split(FIELD_SEP)
    if len(parts) < 8:
        return None
    player, status, artist, title, album, art_url, length_us, pos_us = parts[:8]
    try:
        length_s = max(0.0, int(length_us) / 1_000_000) if length_us else 0.0
    except ValueError:
        length_s = 0.0
    try:
        position_s = max(0.0, int(pos_us) / 1_000_000) if pos_us else 0.0
    except ValueError:
        position_s = 0.0
    return {
        "player": player or "spotify",
        "status": status,
        "artist": artist,
        "title": title,
        "album": album,
        "art_url": art_url,
        "length": length_s,
        "position": min(position_s, length_s) if length_s > 0 else position_s,
    }


def read_now_playing() -> dict | None:
    """Prefer Spotify when running; otherwise fall back to the active MPRIS player."""
    for player in ("spotify", None):
        raw = run_playerctl("metadata", "--format", FORMAT, player=player)
        parsed = parse_metadata(raw)
        if parsed and (parsed["title"] or parsed["artist"]):
            return parsed
    return None


def resolve_art_path(art_url: str, cache_dir: Path = CACHE_DIR) -> Path | None:
    """Return a local image path for `file://` or cached `http(s)://` album art."""
    if not art_url:
        return None
    if art_url.startswith("file://"):
        path = Path(art_url.removeprefix("file://"))
        return path if path.is_file() else None
    if art_url.startswith(("http://", "https://")):
        cache_dir.mkdir(parents=True, exist_ok=True)
        digest = hashlib.sha256(art_url.encode()).hexdigest()[:24]
        target = cache_dir / f"{digest}.img"
        if target.is_file():
            return target
        try:
            req = urllib.request.Request(art_url, headers={"User-Agent": "hyprdots-spotify/1.0"})
            with urllib.request.urlopen(req, timeout=4) as resp:
                data = resp.read(5 * 1024 * 1024)
            if data:
                target.write_bytes(data)
                return target
        except OSError:
            return None
    return None
