"""install/check-hyprland.sh: the config is Lua since Hyprland 0.55, so older versions are refused with a message."""
import pathlib
import subprocess
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "check-hyprland.sh"


def check(version):
    return subprocess.run(["bash", str(SCRIPT), version], capture_output=True, text=True)


class CheckHyprland(unittest.TestCase):
    def test_new_enough(self):
        for version in ("0.55.0", "0.55", "0.57.1", "0.60.0", "1.0"):
            self.assertEqual(check(version).returncode, 0, version)

    def test_too_old(self):
        for version in ("0.54.2", "0.49", "0.9.9"):
            result = check(version)
            self.assertEqual(result.returncode, 1, version)
            self.assertIn("too old", result.stderr)
            self.assertIn(version, result.stderr)


if __name__ == "__main__":
    unittest.main()
