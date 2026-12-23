"""The bar's update icon (waybar/scripts/updates.sh) with the package checks stubbed out and a throwaway hyprdots remote:
it turns purple when update.sh has new commits to bring in, and goes back once they are in."""
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / ".config/waybar/scripts/updates.sh"


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True).stdout


class BarUpdates(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.home, self.dev, self.pc, bins = root / "home", root / "dev", root / "pc", root / "bin"
        for d in (self.home / ".config", bins, root / "run"):
            d.mkdir(parents=True)
        # Nothing pending from pacman, paru or Flatpak unless a test says so
        self.stub(bins, "checkupdates", "exit 2")
        self.stub(bins, "paru", "exit 1")
        self.stub(bins, "flatpak", "exit 0")
        self.bins = bins
        self.env = {**os.environ, "HOME": str(self.home), "XDG_RUNTIME_DIR": str(root / "run"), "PATH": f"{bins}:{os.environ['PATH']}",
                    "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
        bare = root / "remote.git"
        git(root, "init", "-q", "--bare", "-b", "main", str(bare))
        git(root, "clone", "-q", str(bare), str(self.dev))
        (self.dev / ".config/hypr").mkdir(parents=True)
        (self.dev / ".config/hypr/keybinds.lua").write_text("first\n")
        self.publish("first")
        git(root, "clone", "-q", str(bare), str(self.pc))
        os.symlink(self.pc / ".config/hypr", self.home / ".config/hypr")

    def stub(self, bins, name, body):
        path = bins / name
        path.write_text(f"#!/bin/sh\n{body}\n")
        path.chmod(0o755)

    def publish(self, message):
        (self.dev / ".config/hypr/keybinds.lua").write_text(message + "\n")
        git(self.dev, "add", "-A")
        subprocess.run(["git", "commit", "-qm", message], cwd=self.dev, env=self.env, check=True)
        git(self.dev, "push", "-q", "origin", "main")

    def bar(self):
        # The result is shared between bars for 20 s; each run here should check afresh
        for state in Path(self.env["XDG_RUNTIME_DIR"]).glob("waybar-updates-*/state"):
            state.unlink()
        out = subprocess.run(["bash", str(SCRIPT)], env=self.env, capture_output=True, text=True, timeout=60, check=True).stdout
        return json.loads(out)

    def test_up_to_date(self):
        got = self.bar()
        self.assertEqual(got["class"], "updated")

    def test_new_hyprdots_commits_turn_it_purple_and_the_files_are_left_alone(self):
        self.publish("second")
        self.publish("third")
        got = self.bar()
        self.assertEqual(got["class"], "hyprdots")
        self.assertEqual(got["text"], "󰏔")
        self.assertIn("Hyprdots: 2 new", got["tooltip"])
        self.assertEqual((self.pc / ".config/hypr/keybinds.lua").read_text(), "first\n", "only checking, not updating")
        git(self.pc, "merge", "-q", "--ff-only", "origin/main")   # what update.sh does, near enough
        self.assertEqual(self.bar()["class"], "updated")

    def test_purple_wins_over_package_updates(self):
        self.stub(self.bins, "checkupdates", "echo 'linux 1 -> 2'; echo 'mesa 1 -> 2'")
        self.assertEqual(self.bar()["class"], "pending")
        self.publish("second")
        got = self.bar()
        self.assertEqual((got["class"], got["text"]), ("hyprdots", "󰏔 2"))
        self.assertIn("Official: 2", got["tooltip"])

    def test_follows_the_saved_branch(self):
        git(self.dev, "push", "-q", "origin", "main:stable")
        (self.pc / ".update-branch").write_text("stable\n")
        self.publish("on main only")
        self.assertEqual(self.bar()["class"], "updated", "a commit on main is not an update for a stable PC")

    def test_offline_counts_against_the_last_fetch(self):
        self.publish("second")
        self.assertEqual(self.bar()["class"], "hyprdots")
        git(self.pc, "remote", "set-url", "origin", "/nowhere")
        self.assertEqual(self.bar()["class"], "hyprdots")
        git(self.pc, "merge", "-q", "--ff-only", "origin/main")
        self.assertEqual(self.bar()["class"], "updated")


if __name__ == "__main__":
    unittest.main()
