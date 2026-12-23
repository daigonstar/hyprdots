"""Hyprland's Lua config (0.55+) takes only Lua dispatchers: `hyprctl dispatch focuswindow ...` is an error, and quietly
does nothing. This finds any call still written the old way."""
import re
import unittest
from pathlib import Path

CONFIG = Path(__file__).resolve().parents[2] / ".config"
# `hyprctl dispatch name ...` in a command line, or "hyprctl", "dispatch", "name" in a Python list
OLD = re.compile(r"""^(?!\s*(?:#|--)).*hyprctl(?:\s+|",\s*")dispatch(?:\s+|",\s*")[a-z]""")
LUA = re.compile(r"""hyprctl(?:\s+|",\s*")dispatch(?:\s+|",\s*")hl\.""")


class Dispatch(unittest.TestCase):
    def test_the_pattern(self):
        for line in ('run("hyprctl dispatch focuswindow address:0x1")', '["hyprctl", "dispatch", "focuswindow", x]'):
            self.assertTrue(OLD.match(line) and not LUA.search(line), line)
        for line in ('["hyprctl", "dispatch", "hl.dsp.exit()"]', "hyprctl dispatch 'hl.dsp.exit()'"):
            self.assertFalse(OLD.match(line) and not LUA.search(line), line)

    def test_no_old_dispatchers(self):
        found = []
        for path in CONFIG.rglob("*"):
            if path.suffix not in (".py", ".sh", ".lua", ".conf", "") or not path.is_file() or "target" in path.parts:
                continue
            for number, line in enumerate(path.read_text(errors="ignore").splitlines(), 1):
                if OLD.match(line) and not LUA.search(line):
                    found.append(f"{path.relative_to(CONFIG)}:{number}: {line.strip()}")
        self.assertEqual(found, [])


if __name__ == "__main__":
    unittest.main()
