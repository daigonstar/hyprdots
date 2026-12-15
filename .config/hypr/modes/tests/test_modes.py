import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import modes  # noqa: E402

DESKTOP = {"game": False, "dnd": False, "bar_hidden": False}


class Settings(unittest.TestCase):
    def test_built_in(self):
        m = modes.modes({})
        self.assertEqual(list(m), modes.ORDER)
        self.assertTrue(m["gaming"]["game"] and m["gaming"]["dnd"])
        self.assertFalse(m["focus"]["bar"])

    def test_user_settings_lay_over_and_wrong_types_are_ignored(self):
        m = modes.modes({"work": {"apps": ["thunderbird"], "dnd": "yes", "label": "Office"},
                         "focus": {"bar": True}, "party": {"apps": ["x"]}, "gaming": "nonsense"})
        self.assertEqual(m["work"]["apps"], ["thunderbird"])
        self.assertFalse(m["work"]["dnd"])          # a string is not a bool
        self.assertEqual(m["work"]["label"], "Office")
        self.assertTrue(m["focus"]["bar"])
        self.assertNotIn("party", m)
        self.assertEqual(m["gaming"], modes.DEFAULTS["gaming"])
        self.assertEqual(modes.modes({"work": {"apps": [1, 2]}})["work"]["apps"], [])


class Plan(unittest.TestCase):
    def test_gaming_from_everyday(self):
        self.assertEqual(modes.plan(DESKTOP, modes.DEFAULTS["gaming"]), [("game", True), ("dnd", True)])

    def test_nothing_to_do_when_it_is_already_so(self):
        self.assertEqual(modes.plan({"game": True, "dnd": True, "bar_hidden": False}, modes.DEFAULTS["gaming"]), [])

    def test_focus_hides_the_bar_and_everyday_brings_it_back(self):
        self.assertIn(("bar", False), modes.plan(DESKTOP, modes.DEFAULTS["focus"]))
        back = modes.plan({"game": False, "dnd": True, "bar_hidden": True}, modes.DEFAULTS["normal"])
        self.assertEqual(back, [("dnd", False), ("bar", True)])

    def test_apps_and_wallpaper(self):
        work = dict(modes.DEFAULTS["work"], apps=["obsidian"], wallpaper="/tmp/desk.png")
        self.assertEqual(modes.plan(DESKTOP, work), [("wallpaper", "/tmp/desk.png"), ("app", "obsidian")])

    def test_next_goes_round(self):
        self.assertEqual(modes.next_mode("normal"), "gaming")
        self.assertEqual(modes.next_mode("focus"), "normal")
        self.assertEqual(modes.next_mode("unknown"), "gaming")

    def test_describe(self):
        self.assertEqual(modes.describe(modes.DEFAULTS["gaming"]), "Game mode on, do not disturb")
        self.assertEqual(modes.describe(modes.DEFAULTS["normal"]), "Everything as usual")


if __name__ == "__main__":
    unittest.main()
