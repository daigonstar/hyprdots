import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import mpris  # noqa: E402


class Formatting(unittest.TestCase):
    def test_format_time(self):
        self.assertEqual(mpris.format_time(0), "0:00")
        self.assertEqual(mpris.format_time(65), "1:05")
        self.assertEqual(mpris.format_time(3661), "1:01:01")
        self.assertEqual(mpris.format_time(-5), "0:00")


class Parsing(unittest.TestCase):
    def test_parse_metadata(self):
        raw = mpris.FIELD_SEP.join((
            "spotify",
            "Playing",
            "Daft Punk",
            "Instant Crush",
            "Random Access Memories",
            "https://example.com/cover.jpg",
            "337000000",
            "95000000",
        ))
        got = mpris.parse_metadata(raw)
        self.assertEqual(got["player"], "spotify")
        self.assertEqual(got["status"], "Playing")
        self.assertEqual(got["artist"], "Daft Punk")
        self.assertEqual(got["title"], "Instant Crush")
        self.assertEqual(got["length"], 337.0)
        self.assertEqual(got["position"], 95.0)

    def test_parse_empty_returns_none(self):
        self.assertIsNone(mpris.parse_metadata(""))
        self.assertIsNone(mpris.parse_metadata("incomplete"))


class ArtPath(unittest.TestCase):
    def test_local_file_url(self):
        with tempfile.NamedTemporaryFile(suffix=".png") as f:
            self.assertEqual(mpris.resolve_art_path(f"file://{f.name}"), Path(f.name))
        self.assertIsNone(mpris.resolve_art_path("file:///nonexistent/art.png"))


if __name__ == "__main__":
    unittest.main()
