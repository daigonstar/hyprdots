"""Every setting the app can change: where it lives, how it is edited and what it means.

Defaults here are only a fallback. The shared user_settings.toml wins over them, so the "default" a
user sees is the same one the assistant and monitor use."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

PAGES = ["Assistant", "Assistant Monitor", "Calendar", "Network", "Cloud drives", "Displays", "Workspaces", "Window rules", "Power & lock", "Theme",
         "Bar layout", "Launcher", "Hyprland", "Keybinds", "File types", "Hyprdots"]

# One short explanation shown at the top of each page
PAGE_INTRO = {
    "User": "Your name, your picture and your password.",
    "Computer": "This PC's name, what kind of device it is, what is inside it, its clock and its language. "
                "Changes apply straight away and ask for your password.",
    "Performance": "Keeps the CPU, graphics card and RAM inside safe limits, so a long game does not freeze the PC.",
    "Assistant": "Hearthling, the local AI helper you open with Super+C: which models it uses and how it behaves.",
    "Assistant Monitor": "This is NOT about your screens. It is the assistant's background health monitor: every few minutes it checks "
                         "your PC (failed services, full disks, heat, pending updates) and sends a desktop notification when something is "
                         "wrong. For screen layout see the Displays page.",
    "Calendar": "Calendars shown in the clock popup and readable by the assistant. Links stay private on this computer.",
    "Network": "Wi-Fi, and how each connection gets its address: automatically or fixed (static), its DNS servers and extra "
               "routes. Changes apply straight away through the network manager this PC already uses (NetworkManager, "
               "systemd-networkd, ConnMan, dhcpcd or netctl). Changing system network files asks for your password.",
    "Cloud drives": "Your online accounts (Google Drive, OneDrive, Dropbox, Nextcloud, ownCloud, WebDAV) shown as normal folders in "
                    "Thunar. Each one appears in the Thunar sidebar and under ~/Cloud, and reconnects by itself when you log in. "
                    "Passwords and tokens are kept by rclone, never in these settings files.",
    "Displays": "Your screens: resolution, refresh rate, scale, rotation and where each one sits. Changes apply straight away and you "
                "get a few seconds to confirm, so a bad choice undoes itself. Remembered in monitors.lua.",
    "Window rules": "Decide what happens when a window opens: which workspace or screen it goes to, whether it floats, and more. "
                    "Rules apply to windows opened after you save.",
    "Workspaces": "Super+1 to Super+0 switch between ten workspaces. Choose which screen each one opens on, which one a screen "
                  "starts on, and give it a name or an app to open. Saved to workspaces.lua when you press Save: Hyprland reloads "
                  "and open workspaces move to their screen.",
    "Power & lock": "What happens when you step away: when the screen locks, when the screens switch off and when the PC goes "
                    "to sleep. Applied as soon as you save. Set a time to 0 to switch that step off.",
    "Theme": "One look for the whole desktop, built from your wallpaper: the bar, notifications, launchers, window borders, "
             "the lock screen and your apps. Each part below takes one of the colours wallust picked from your wallpaper, so "
             "it still changes with it. Saving applies it straight away; apps that are already open pick up new colours "
             "when you restart them.",
    "Bar layout": "Where each module sits on the bar.",
    "Launcher": "The app launcher you open with Super+Space. Type to find an app, or a sum (12*7) for its answer, > before a "
                "command to run it in your terminal, ? before words to search the web, or lock, sleep, reboot or shut down. "
                "Its colours and font come from the Theme page. Changes show the next time it opens.",
    "Hyprland": "How the desktop looks and how your keyboard, mouse and touchpad behave. After saving you are offered a reload. "
                "Hover over an option for more detail.",
    "Keybinds": "Select an action and press Enter to give it a new key combo. Open the first item for how to add your own. "
                "Super is the Windows key. Applied when Hyprland reloads.",
    "File types": "Which app opens each kind of file: links, pictures, video, PDFs and so on. Changes apply straight away and are "
                  "kept in ~/.config/mimeapps.list, which every desktop app reads.",
    "Hyprdots": "Default apps for the keybinds, and what starts when you log in.",
}


@dataclass(frozen=True)
class Setting:
    page: str
    section: str                       # TOML section in user_settings.local.toml
    key: str
    label: str
    kind: str                          # choice | bool | int | float | text | list | model | vision_model | mode_model | palette | font
    default: Any
    help: str
    choices: tuple = ()                # ((value, label), ...)
    allow_custom: bool = False
    lo: float | None = None
    hi: float | None = None
    step: float = 1
    unit: str = ""
    effect: str = "next time the assistant starts"
    lua: tuple = ()                    # path inside hl.config({...}) for Hyprland settings
    group: str = ""
    tip: str = ""                      # longer explanation shown when hovering the row (GTK window)

    @property
    def id(self) -> str:
        return f"{self.section}.{self.key}"


def _c(*pairs):
    return tuple(pairs)


ACCENTS = _c(("36", "Cyan"), ("35", "Magenta"), ("34", "Blue"), ("32", "Green"), ("33", "Yellow"), ("31", "Red"), ("37", "White"))
KEEP_ALIVE = _c(("30s", "30 seconds (frees the GPU quickly)"), ("5m", "5 minutes"), ("30m", "30 minutes"),
                ("2h", "2 hours"), ("-1", "Never unload"))
CONTEXT = _c((8192, "8192 (small, least memory)"), (16384, "16384 (default)"), (24576, "24576"), (32768, "32768 (needs a big GPU)"))
KB_LAYOUTS = _c(("gb", "gb - United Kingdom"), ("us", "us - United States"), ("de", "de - German"), ("fr", "fr - French"),
                ("es", "es - Spanish"), ("it", "it - Italian"), ("pt", "pt - Portuguese"), ("se", "se - Swedish"),
                ("no", "no - Norwegian"), ("dk", "dk - Danish"), ("fi", "fi - Finnish"), ("pl", "pl - Polish"),
                ("ie", "ie - Irish"), ("br", "br - Brazilian"))
KB_OPTIONS = _c(("", "None"), ("caps:escape", "Caps Lock is another Escape"), ("caps:ctrl_modifier", "Caps Lock is another Ctrl"),
                ("ctrl:swapcaps", "Swap Caps Lock and left Ctrl"), ("compose:ralt", "Right Alt is the Compose key"),
                ("caps:none", "Caps Lock does nothing"))
ACCEL = _c(("", "Device default"), ("adaptive", "Adaptive (speeds up with faster moves)"), ("flat", "Flat (same speed always, good for games)"))
POWER_EFFECT = "as soon as you save"
THEME_EFFECT = "as soon as you save"
from .theme_override import CHOICES as _OVERRIDES  # noqa: E402  (theme overrides: theme_override.py)
from .design import ROLES as _ROLES  # noqa: E402  (the colour roles, shared with the parts of the desktop that use them)
_ROLE_GROUPS = {"base": "Large panels", "base_text": "Large panels", "surface": "Bar and cards", "surface_alt": "Bar and cards",
                "text": "Bar and cards", "accent": "Highlights", "secondary": "Highlights", "muted": "Highlights",
                "icons": "Highlights", "attention": "Highlights"}
BAR_STYLES = _c(("islands", "Islands"), ("solid", "Solid strip"), ("floating", "Floating bar"), ("bubbles", "Bubbles"),
                ("minimal", "Minimal"))
LOCK_EFFECT = "the next time the screen locks"
LOCK_BACKGROUNDS = _c(("wallpaper", "Your wallpaper"), ("wallpaper_blur", "Your wallpaper, blurred"),
                      ("screenshot_blur", "What was on screen, blurred"))
CLOCK_FORMATS = _c(("24h", "24-hour (21:30)"), ("12h", "12-hour (9:30 PM)"))
CLOCK_WEIGHTS = _c((100, "Thin"), (200, "Extra light"), (300, "Light"), (400, "Regular"), (600, "Bold"))
CLOCK_POSITIONS = _c(("centre", "Centre"), ("top", "Higher up"))
PASSWORD_STYLES = _c(("underline", "A line at the bottom"), ("box", "A box under the clock"))
LOCK_SCREENS = _c(("all", "Keep every screen on"), ("focused", "Only the screen you were using"))
CACHE_MODES = _c(("full", "Keep a local copy"), ("writes", "Stream from the server"))
CLOUD_EFFECT = "when the cloud drives restart"
LAUNCHER_EFFECT = "the next time the launcher opens"
LAUNCHER_STYLES = _c(("categories", "Categories: groups on the left, apps on the right"),
                     ("spotlight", "Spotlight: a search pill; results appear as you type"),
                     ("grid", "Grid: a full screen library with an A to Z"), ("compact", "Compact: a slim numbered list under the bar"),
                     ("dock", "Dock: a strip of icons along the bottom; type to search"),
                     ("orbit", "Orbit: a ring of apps circling the search box"),
                     ("carousel", "Carousel: cards that flip past in 3D"),
                     ("terminal", "Terminal: a glowing green screen"),
                     ("bubbles", "Bubbles: apps float, the ones you use most biggest"))
LAUNCHER_SIZES = _c((85, "Small"), (100, "Standard"), (115, "Large"), (130, "Extra large"))
LAUNCHER_ICONS = _c((80, "Smaller"), (100, "Standard"), (125, "Bigger"), (150, "Biggest"))
SEARCH_ENGINES = _c(("duckduckgo", "DuckDuckGo"), ("google", "Google"), ("brave", "Brave Search"), ("startpage", "Startpage"))
SUPER_LOGOS = _c(("arch", "Arch logo"), ("tux", "Tux the penguin"), ("text", "The word SUPER"))
FOLLOW = _c((0, "0 - Click to focus"), (1, "1 - Focus follows the mouse"), (2, "2 - Follows, but cursor is not moved"),
            (3, "3 - Follows and the cursor is independent"))

ASSISTANT, MONITOR, CALENDAR, NETWORK, CLOUD, DISPLAYS, WORKSPACES, WINDOW_RULES, POWER, THEME, BAR_LAYOUT, LAUNCHER, HYPRLAND, KEYBINDS, FILETYPES, \
    HYPRDOTS = PAGES

SETTINGS: list[Setting] = [
    # ---- Assistant -------------------------------------------------------------------------------------
    Setting(ASSISTANT, "assistant", "model", "Chat model", "model", "gpt-oss:20b",
            "The model that answers you and calls tools. It must support tool calling. gpt-oss is what the assistant was tuned for; "
            "bigger models are smarter but need more GPU memory.", group="Models"),
    Setting(ASSISTANT, "assistant", "vision_model", "Vision model", "vision_model", "qwen2.5vl:7b",
            "Reads screenshots and pasted images. 'Same as chat model' works when your chat model can see images (qwen3.5 can) and saves "
            "loading a second model. Choose None to switch image features off (no screenshot tool, no /paste).", group="Models"),
    Setting(ASSISTANT, "assistant", "think_effort", "Thinking effort", "choice", "medium",
            "How hard the model thinks before answering. Higher is slower but better on hard problems.",
            choices=_c(("low", "Low - quick answers"), ("medium", "Medium"), ("high", "High - slowest, most careful")), group="Behaviour"),
    Setting(ASSISTANT, "assistant", "show_thinking", "Show live reasoning", "bool", True,
            "Watch the model think while it works. You can toggle this inside the chat with /think.", group="Behaviour"),
    Setting(ASSISTANT, "assistant", "fact_check", "Fact-check answers", "bool", True,
            "Before replying, check the answer against what was actually looked up, and send the assistant back to verify "
            "anything it took from memory. Slower, but far fewer made-up specs.", group="Behaviour"),
    Setting(ASSISTANT, "assistant", "searxng_url", "SearXNG address", "text", "",
            "Your own SearXNG search service, for example http://127.0.0.1:8888. Gives the assistant far better web searches "
            "than the public engines, which often block it. Leave empty if you do not run one.", group="Behaviour"),
    Setting(ASSISTANT, "assistant", "max_tool_steps", "Tool steps per question", "int", 30,
            "How many tool calls the assistant may make for one question before it has to answer.", lo=5, hi=60, group="Behaviour"),
    Setting(ASSISTANT, "assistant", "keep_alive", "Keep model loaded", "choice", "30s",
            "How long a model stays in GPU memory after your last question. Longer is faster to reply but holds memory.",
            choices=KEEP_ALIVE, allow_custom=True, group="Performance"),
    Setting(ASSISTANT, "assistant", "num_ctx", "Context window", "choice", 16384,
            "How much conversation the model can see, in tokens. Bigger needs more GPU memory (about 3 GB extra at 16384 on a 14B model).",
            choices=CONTEXT, allow_custom=True, group="Performance"),
    Setting(ASSISTANT, "assistant", "interface", "Window", "choice", "app",
            "Where Super+C opens the assistant. The app has chat bubbles, Allow/Deny buttons, code blocks with Copy and Run, and a "
            "terminal inside it; colours follow the Theme page. The terminal version is the original text interface.",
            choices=_c(("app", "App window"), ("terminal", "Terminal")), group="Look"),
    Setting(ASSISTANT, "assistant", "accent", "Accent colour", "choice", "36",
            "Colour of the prompt and banner in the terminal version.", choices=ACCENTS, group="Look"),
    Setting(ASSISTANT, "assistant", "animated_logo", "Animated logo", "bool", True,
            "Spin the logo in the startup banner.", group="Look"),
    Setting(ASSISTANT, "assistant", "command_timeout", "Read-only command timeout", "int", 20,
            "Seconds a command the assistant runs on its own may take.", lo=5, hi=120, unit="s", group="Limits"),
    Setting(ASSISTANT, "assistant", "confirmed_command_timeout", "Approved command timeout", "int", 180,
            "Seconds a command you approved may take (installs, sudo).", lo=30, hi=1800, unit="s", group="Limits"),
    Setting(ASSISTANT, "assistant", "web_timeout", "Web request timeout", "int", 15,
            "Seconds before a web request gives up.", lo=5, hi=60, unit="s", group="Limits"),
    # ---- Monitor ---------------------------------------------------------------------------------------
    Setting(THEME, "wallpaper", "pause_for_models", "Pause a video wallpaper while the assistant works", "bool", True,
            "Stops the video while Hearthling's model is thinking, and plays it again after. The still frame it was made from stays on screen.",
            tip="The video and the model both use the graphics card. A crash on 14 November began when they overlapped, so this keeps them apart. "
                "Turn it off if you would rather keep the video moving.",
            effect="the next time you ask the assistant something", group="Video wallpaper"),
    Setting(THEME, "wallpaper", "pause_for_games", "Pause a video wallpaper while a game runs", "bool", True,
            "Stops the video when a game opens from Steam, Lutris, Heroic or Wine, and plays it again when the game closes.",
            tip="Games get the whole graphics card, and a video wallpaper behind them is work they do not need. Game mode (Super+Shift+G) does this too.",
            effect="the next time a game opens", group="Video wallpaper"),
    Setting(MONITOR, "monitor", "defer_when_busy", "Pause while gaming", "bool", True,
            "Skip the health check while a game is running or the GPU is busy, so it never causes a stutter.",
            effect="on the next health check", group="Behaviour"),
    Setting(MONITOR, "monitor", "busy_gpu_pct", "Busy GPU level", "int", 60,
            "GPU load that counts as busy (sustained for a few seconds).", lo=20, hi=100, unit="%",
            effect="on the next health check", group="Behaviour"),
    Setting(MONITOR, "monitor", "renotify_hours", "Repeat a warning after", "int", 6,
            "Hours before you are reminded about a problem that is still open.", lo=1, hi=72, unit="h",
            effect="on the next health check", group="Behaviour"),
    Setting(MONITOR, "monitor", "journal_window", "Look back for errors", "choice", "30 minutes ago",
            "How far back the monitor reads the system journal.",
            choices=_c(("10 minutes ago", "10 minutes"), ("30 minutes ago", "30 minutes"), ("1 hour ago", "1 hour"), ("3 hours ago", "3 hours")),
            allow_custom=True, effect="on the next health check", group="Behaviour"),
    Setting(MONITOR, "monitor", "disk_warn", "Disk warning", "int", 85, "Warn when a disk is this full.", lo=50, hi=99, unit="%",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "disk_crit", "Disk critical", "int", 95, "Critical alert when a disk is this full.", lo=60, hi=100, unit="%",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "mem_warn_pct", "Low memory warning", "int", 10, "Warn when available RAM falls below this.", lo=2, hi=50, unit="%",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "swap_warn_pct", "Swap warning", "int", 50, "Warn when swap use is above this.", lo=10, hi=100, unit="%",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "temp_warn", "Temperature warning", "int", 85, "Warning temperature.", lo=50, hi=110, unit="°C",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "temp_crit", "Temperature critical", "int", 95, "Critical temperature.", lo=60, hi=120, unit="°C",
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "updates_warn", "Pending updates warning", "int", 50, "Flag when this many updates are waiting.", lo=5, hi=500,
            effect="on the next health check", group="Thresholds"),
    Setting(MONITOR, "monitor", "journal_ignore", "Ignored journal sources", "list", ["bluetoothd", "kwin_wayland", "sddm-helper"],
            "Noisy programs whose log errors are skipped. Separate several with commas.",
            effect="on the next health check", group="Ignore lists"),
    Setting(MONITOR, "monitor", "units_ignore", "Ignored failed services", "list", ["systemd-pcr*", "systemd-tpm2-setup*"],
            "Failed services to ignore, with * wildcards. Separate several with commas.",
            effect="on the next health check", group="Ignore lists"),
    # ---- Hyprland (written to user_overrides.lua, applied with a reload) ------------------------------------
    Setting(HYPRLAND, "hyprland", "gaps_in", "Gap between windows", "int", 5, "Space between tiled windows.", lo=0, hi=50, unit="px",
            effect="when Hyprland reloads", lua=("general", "gaps_in"), group="Windows"),
    Setting(HYPRLAND, "hyprland", "gaps_out", "Gap at screen edges", "int", 10, "Space between windows and the screen edge.", lo=0, hi=100, unit="px",
            effect="when Hyprland reloads", lua=("general", "gaps_out"), group="Windows"),
    Setting(HYPRLAND, "hyprland", "border_size", "Border thickness", "int", 2, "Width of window borders. 0 removes them.", lo=0, hi=10, unit="px",
            effect="when Hyprland reloads", lua=("general", "border_size"), group="Windows"),
    Setting(HYPRLAND, "hyprland", "rounding", "Corner rounding", "int", 18, "How round window corners are. 0 is square.", lo=0, hi=40, unit="px",
            effect="when Hyprland reloads", lua=("decoration", "rounding"), group="Windows"),
    Setting(HYPRLAND, "hyprland", "layout", "Tiling layout", "choice", "dwindle",
            "dwindle splits each window in two; master keeps one big window with a stack beside it; scrolling puts windows "
            "side by side on a strip that scrolls, so a new window adds a column instead of shrinking the others.",
            choices=_c(("dwindle", "dwindle - binary splits"), ("master", "master - one main window"),
                       ("scrolling", "scrolling - a strip of columns")),
            effect="when Hyprland reloads", lua=("general", "layout"), group="Windows"),
    Setting(HYPRLAND, "hyprland", "resize_on_border", "Resize by dragging window edges", "bool", False, 'Grab the edge or border of a tiled or floating window with the mouse to resize it.',
            effect="when Hyprland reloads", lua=('general', 'resize_on_border'), group="Windows"),
    Setting(HYPRLAND, "hyprland", "active_opacity", "Focused window opacity", "float", 1.0, "1.0 is fully solid.", lo=0.3, hi=1.0, step=0.05,
            effect="when Hyprland reloads", lua=("decoration", "active_opacity"), group="Effects"),
    Setting(HYPRLAND, "hyprland", "inactive_opacity", "Unfocused window opacity", "float", 1.0, "Lower makes windows you are not using fade.",
            lo=0.3, hi=1.0, step=0.05, effect="when Hyprland reloads", lua=("decoration", "inactive_opacity"), group="Effects"),
    Setting(HYPRLAND, "hyprland", "blur", "Background blur", "bool", True, "Blur what is behind transparent windows. Costs some GPU.",
            effect="when Hyprland reloads", lua=("decoration", "blur", "enabled"), group="Effects"),
    Setting(HYPRLAND, "hyprland", "shadow", "Window shadows", "bool", False, "Draw a shadow behind windows.",
            effect="when Hyprland reloads", lua=("decoration", "shadow", "enabled"), group="Effects"),
    Setting(HYPRLAND, "hyprland", "animations", "Animations", "bool", True, "Window and workspace animations. Turn off for a snappier feel.",
            effect="when Hyprland reloads", lua=("animations", "enabled"), group="Effects"),
    Setting(HYPRLAND, "hyprland", "dim_inactive", "Dim unfocused windows", "bool", False, 'Darkens every window except the one you are using.',
            effect="when Hyprland reloads", lua=('decoration', 'dim_inactive'), group="Effects"),
    Setting(HYPRLAND, "hyprland", "dim_strength", "Dim amount", "float", 0.5, 'How dark unfocused windows get when dimming is on.', lo=0.05, hi=1.0, step=0.05,
            effect="when Hyprland reloads", lua=('decoration', 'dim_strength'), group="Effects"),
    Setting(HYPRLAND, "hyprland", "blur_size", "Blur strength", "int", 3, 'How far the blur spreads behind transparent windows and the bar.', lo=1, hi=20,
            effect="when Hyprland reloads", lua=('decoration', 'blur', 'size'), group="Effects"),
    Setting(HYPRLAND, "hyprland", "blur_passes", "Blur smoothness", "int", 1, 'More passes look smoother but cost more GPU.', lo=1, hi=4,
            effect="when Hyprland reloads", lua=('decoration', 'blur', 'passes'), group="Effects"),
    Setting(HYPRLAND, "hyprland", "kb_layout", "Keyboard layout", "choice", "us", "Your keyboard layout code.", choices=KB_LAYOUTS, allow_custom=True,
            effect="when Hyprland reloads", lua=("input", "kb_layout"), group="Keyboard"),
    Setting(HYPRLAND, "hyprland", "kb_variant", "Keyboard variant", "text", "", "Optional layout variant such as dvorak or intl. Leave empty for the standard one.",
            effect="when Hyprland reloads", lua=("input", "kb_variant"), group="Keyboard"),
    Setting(HYPRLAND, "hyprland", "kb_options", "Extra keyboard options", "choice", '', 'Small changes to what some keys do, such as using Caps Lock as Escape.', choices=KB_OPTIONS, allow_custom=True,
            effect="when Hyprland reloads", lua=('input', 'kb_options'), group="Keyboard",
            tip='Something else... takes any XKB option, several separated by commas, for example caps:escape,compose:ralt.'),
    Setting(HYPRLAND, "hyprland", "repeat_delay", "Key repeat delay", "int", 600, 'How long to hold a key before it starts repeating.', lo=150, hi=1500, step=25, unit="ms",
            effect="when Hyprland reloads", lua=('input', 'repeat_delay'), group="Keyboard"),
    Setting(HYPRLAND, "hyprland", "repeat_rate", "Key repeat speed", "int", 25, 'How many times a second a held key repeats.', lo=5, hi=80, unit="per second",
            effect="when Hyprland reloads", lua=('input', 'repeat_rate'), group="Keyboard"),
    Setting(HYPRLAND, "hyprland", "numlock", "Num Lock on at login", "bool", False, 'Turns the number pad on when you log in.',
            effect="when Hyprland reloads", lua=('input', 'numlock_by_default'), group="Keyboard"),
    Setting(HYPRLAND, "hyprland", "follow_mouse", "Focus follows mouse", "choice", 1, "Whether moving the mouse over a window focuses it.", choices=FOLLOW,
            effect="when Hyprland reloads", lua=("input", "follow_mouse"), group="Mouse"),
    Setting(HYPRLAND, "hyprland", "sensitivity", "Mouse sensitivity", "float", 0.0, "-1.0 is slowest, 1.0 fastest, 0 is unchanged.", lo=-1.0, hi=1.0, step=0.1,
            effect="when Hyprland reloads", lua=("input", "sensitivity"), group="Mouse"),
    Setting(HYPRLAND, "hyprland", "accel_profile", "Pointer acceleration", "choice", '', 'Whether the pointer goes further when you move the mouse faster.', choices=ACCEL,
            effect="when Hyprland reloads", lua=('input', 'accel_profile'), group="Mouse",
            tip='Adaptive suits everyday use. Flat makes the pointer move the same distance for the same hand movement whatever the speed, which many people prefer for games and drawing.'),
    Setting(HYPRLAND, "hyprland", "left_handed", "Left-handed buttons", "bool", False, 'Swaps the left and right mouse buttons.',
            effect="when Hyprland reloads", lua=('input', 'left_handed'), group="Mouse"),
    Setting(HYPRLAND, "hyprland", "scroll_factor", "Mouse scroll speed", "float", 1.0, 'How far one notch of the wheel scrolls. 1.0 is normal.', lo=0.2, hi=3.0, step=0.1,
            effect="when Hyprland reloads", lua=('input', 'scroll_factor'), group="Mouse"),
    Setting(HYPRLAND, "hyprland", "natural_scroll", "Natural scrolling", "bool", False, "Content follows your fingers, like a phone.",
            effect="when Hyprland reloads", lua=("input", "touchpad", "natural_scroll"), group="Touchpad"),
    Setting(HYPRLAND, "hyprland", "tap_to_click", "Tap to click", "bool", True, 'A light tap on the touchpad counts as a click.',
            effect="when Hyprland reloads", lua=('input', 'touchpad', 'tap_to_click'), group="Touchpad"),
    Setting(HYPRLAND, "hyprland", "disable_while_typing", "Ignore the touchpad while typing", "bool", True, 'Stops a palm brushing the touchpad from moving the pointer while you type.',
            effect="when Hyprland reloads", lua=('input', 'touchpad', 'disable_while_typing'), group="Touchpad"),
    Setting(HYPRLAND, "hyprland", "clickfinger", "Two-finger click is a right click", "bool", False, 'Click with two fingers anywhere on the pad for a right click, instead of clicking its bottom-right corner.',
            effect="when Hyprland reloads", lua=('input', 'touchpad', 'clickfinger_behavior'), group="Touchpad"),
    Setting(HYPRLAND, "hyprland", "touchpad_scroll_factor", "Touchpad scroll speed", "float", 1.0, 'How far a two-finger swipe scrolls. 1.0 is normal.', lo=0.2, hi=3.0, step=0.1,
            effect="when Hyprland reloads", lua=('input', 'touchpad', 'scroll_factor'), group="Touchpad"),
    Setting(HYPRLAND, "hyprland", "hide_on_key_press", "Hide the pointer while typing", "bool", False, 'It comes back as soon as you move the mouse.',
            effect="when Hyprland reloads", lua=('cursor', 'hide_on_key_press'), group="Cursor"),
    Setting(HYPRLAND, "hyprland", "cursor_timeout", "Hide the pointer after", "int", 0, 'Hides a still pointer after this many seconds. 0 never hides it.', lo=0, hi=120, unit="s",
            effect="when Hyprland reloads", lua=('cursor', 'inactive_timeout'), group="Cursor"),
    Setting(HYPRLAND, "hyprland", "no_warps", "Leave the pointer where it is", "bool", False, 'Normally the pointer jumps to a window when you focus it with the keyboard. On keeps it where you left it.',
            effect="when Hyprland reloads", lua=('cursor', 'no_warps'), group="Cursor"),
    Setting(HYPRLAND, "hyprland", "focus_on_activate", "Switch to windows that ask for attention", "bool", False, 'When an app asks to be shown (for example a link opening in your browser), go straight to it.',
            effect="when Hyprland reloads", lua=('misc', 'focus_on_activate'), group="Behaviour",
            tip='Off: the app is only marked as wanting attention, and you switch to it yourself. On can pull you away from what you are doing, for example while gaming.'),
    Setting(HYPRLAND, "hyprland", "workspace_back_and_forth", "Press a workspace's key again to go back", "bool", False, 'Pressing Super and the number of the workspace you are already on takes you to the one you were on before.',
            effect="when Hyprland reloads", lua=('binds', 'workspace_back_and_forth'), group="Behaviour"),
    Setting(HYPRLAND, "hyprland", "middle_click_paste", "Middle-click paste", "bool", True, 'Paste the last text you selected with the middle mouse button.',
            effect="when Hyprland reloads", lua=('misc', 'middle_click_paste'), group="Behaviour"),
    Setting(HYPRLAND, "hyprland", "force_zero_scaling", "Sharp old apps on scaled screens", "bool", False, 'Stops older (XWayland) apps looking blurry on a screen with a scale above 1. They may draw small instead.',
            effect="when Hyprland reloads", lua=('xwayland', 'force_zero_scaling'), group="Behaviour",
            tip='Only matters if a screen on the Displays page has a scale other than 1. Steam and some games are XWayland apps.'),
    Setting(HYPRLAND, "hyprland", "mouse_wakes", "Wake the screens with the mouse", "bool", False, 'Moving the mouse turns the screens back on after they switch off.',
            effect="when Hyprland reloads", lua=('misc', 'mouse_move_enables_dpms'), group="Behaviour"),
    Setting(HYPRLAND, "hyprland", "key_wakes", "Wake the screens with the keyboard", "bool", False, 'Pressing a key turns the screens back on after they switch off.',
            effect="when Hyprland reloads", lua=('misc', 'key_press_enables_dpms'), group="Behaviour"),
    # ---- Launcher (read by hypr/launcher/launcher.py each time it opens) ---------------------------------------
    Setting(LAUNCHER, "launcher", "style", "Style", "choice", "categories", "How the launcher looks and where it opens.",
            choices=LAUNCHER_STYLES, effect=LAUNCHER_EFFECT, group="Look",
            tip="Every style searches the same way; only the layout changes. Use Try it to see the one you picked."),
    Setting(LAUNCHER, "launcher", "size", "Size", "choice", 100, "How big the launcher is, text and icons included.",
            choices=LAUNCHER_SIZES, effect=LAUNCHER_EFFECT, group="Look",
            tip="Grid always fills the screen, so for Grid this only changes the icons and text."),
    Setting(LAUNCHER, "launcher", "icon_size", "Icon size", "choice", 100, "The app icons, on top of the size above.",
            choices=LAUNCHER_ICONS, effect=LAUNCHER_EFFECT, group="Look"),
    Setting(LAUNCHER, "launcher", "transparency", "Transparency", "int", 0,
            "How much of your desktop shows through the launcher. 0 is solid.", lo=0, hi=70, step=5, unit="%",
            effect=LAUNCHER_EFFECT, group="Look",
            tip="Above about 30% text behind the launcher can make app names harder to read."),
    Setting(LAUNCHER, "launcher", "dim", "Darken the screen behind", "int", 35,
            "How much the rest of the screen darkens while the launcher is open. 0 leaves it as it is.", lo=0, hi=85,
            step=5, unit="%", effect=LAUNCHER_EFFECT, group="Look",
            tip="Grid covers the whole screen, so it uses Transparency instead."),
    Setting(LAUNCHER, "launcher", "rounding", "Rounded corners", "int", 22, "0 gives square corners.", lo=0, hi=40,
            unit="px", effect=LAUNCHER_EFFECT, group="Look"),
    Setting(LAUNCHER, "launcher", "outline", "Outline in the accent colour", "bool", True,
            "A thin line around the launcher in the Theme page's accent colour.", effect=LAUNCHER_EFFECT, group="Look"),
    Setting(LAUNCHER, "launcher", "hints", "Show key hints", "bool", True,
            "The line at the bottom: Enter opens, arrows move, Esc closes.", effect=LAUNCHER_EFFECT, group="Look"),
    Setting(LAUNCHER, "launcher", "search_engine", "Web search", "choice", "duckduckgo",
            "Where ? searches go. Type ? and then your words, for example ? arch wiki bluetooth.",
            choices=SEARCH_ENGINES, effect=LAUNCHER_EFFECT, group="Searching"),
    Setting(LAUNCHER, "launcher", "rank_by_use", "Put the apps you use most first", "bool", True,
            "Learns which apps you open, so they come first in results and in Frequent.", effect=LAUNCHER_EFFECT,
            group="Searching",
            tip="What you opened recently counts most, and it fades over about a month. The list stays on this computer "
                "(~/.local/state/hyprdots/launcher-usage.json); Clear history below wipes it."),
    # ---- Power & lock (written to hypridle.local.conf, see idle.py) -------------------------------------------
    Setting(POWER, "power", "lock_after", "Lock the screen after", "int", 0,
            "Minutes without using the PC before it locks. 0 never locks by itself.", lo=0, hi=240, unit="min",
            effect=POWER_EFFECT, group="When you step away",
            tip="Locking shows the lock screen; your apps keep running. Super+L or the power menu locks straight away."),
    Setting(POWER, "power", "screen_off_after", "Switch the screens off after", "int", 30,
            "Minutes without using the PC before the screens turn off. 0 keeps them on.", lo=0, hi=240, unit="min",
            effect=POWER_EFFECT, group="When you step away",
            tip="Moving the mouse or pressing a key turns them back on (see Wake the screens on the Hyprland page)."),
    Setting(POWER, "power", "suspend_after", "Go to sleep after", "int", 0,
            "Minutes without using the PC before it goes to sleep. 0 never sleeps by itself.", lo=0, hi=720, unit="min",
            effect=POWER_EFFECT, group="When you step away",
            tip="Sleep saves power but stops everything, including downloads, game servers and the cloud drives. "
                "Apps that are playing video or audio can keep the PC awake."),
    Setting(POWER, "power", "lock_screens", "Screens while locked", "choice", "all",
            "Which screens stay on behind the lock screen. The others switch off until you unlock.",
            choices=LOCK_SCREENS, allow_custom=True, effect=POWER_EFFECT, group="When you step away",
            tip="Only the screen you were using: whichever screen had your mouse or keyboard focus when it locked. "
                "Picking a screen by name always keeps that one, and the clock and password line show there."),
    Setting(POWER, "power", "lock_before_sleep", "Lock before going to sleep", "bool", True,
            "So the PC wakes up at the lock screen.", effect=POWER_EFFECT, group="When you step away"),
    # ---- Lock screen look (written to hyprlock.local.conf, see lockscreen.py) --------------------------------
    Setting(POWER, "lockscreen", "background", "Background", "choice", 'wallpaper',
            'What the lock screen shows behind the clock.', choices=LOCK_BACKGROUNDS,
            effect=LOCK_EFFECT, group="Lock screen",
            tip='Your wallpaper follows whatever you pick with the wallpaper picker (Super+W). What was on screen shows your open windows blurred, so nothing on them can be read.'),
    Setting(POWER, "lockscreen", "darken", "Darken the background", "int", 35,
            'Makes the clock easier to read on a bright wallpaper. 0 leaves it as it is.', lo=0, hi=90, step=5, unit="%",
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "clock_format", "Clock", "choice", '24h',
            'How the time is shown.', choices=CLOCK_FORMATS,
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "clock_weight", "Clock thickness", "choice", 200,
            'Thin and light look sleek; bold is easiest to read from across the room.', choices=CLOCK_WEIGHTS,
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "clock_size", "Clock size", "int", 140,
            'Size of the time.', lo=60, hi=240, step=10, unit="pt",
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "clock_position", "Clock position", "choice", 'centre',
            'Where the clock and date sit.', choices=CLOCK_POSITIONS,
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "show_date", "Show the date", "bool", True,
            'The day and date under the clock.',
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "show_user", "Show your username", "bool", False,
            'Your user name near the password.',
            effect=LOCK_EFFECT, group="Lock screen"),
    Setting(POWER, "lockscreen", "password", "Password", "choice", 'underline',
            'Where you type your password.', choices=PASSWORD_STYLES,
            effect=LOCK_EFFECT, group="Lock screen",
            tip='A line at the bottom only shows dots as you type, on a thin line. A box under the clock shows a rounded box with a Password hint that turns green or red when you press Enter.'),
    Setting(POWER, "lockscreen", "grace", "Unlock without a password for", "int", 0,
            'Seconds after locking during which moving the mouse or pressing a key unlocks again. 0 always asks.', lo=0, hi=30, unit="s",
            effect=LOCK_EFFECT, group="Lock screen",
            tip='Handy if you lock by accident or the idle lock catches you reading. Leave it at 0 if others use the room.'),
    Setting(POWER, "lockscreen", "fade", "Fade in and out", "bool", True,
            'A short fade when the lock screen appears and goes.',
            effect=LOCK_EFFECT, group="Lock screen"),
    # ---- Theme (colour roles and font, see design.py: the bar, notifications, rofi, borders, GTK windows) ----------
    Setting(THEME, "theme", "override", "Theme override", "choice", "none",
            "A ready-made look for the whole desktop. Your own settings below are kept and come back when you pick None.",
            choices=_OVERRIDES, effect=THEME_EFFECT, group="Theme overrides",
            tip="XP style: a blue taskbar along the bottom with a green start button, beige windows with blue title bars, "
                "a Tahoma-like font and a green hill wallpaper. It sets its own wallpaper and puts yours back when you "
                "switch to None. An original recreation: no Microsoft artwork, icons, sounds or fonts are used."),
    *[Setting(THEME, "theme", f"override_wallpaper_{key}", f"{name} wallpaper", "text", "",
              f"A picture of your own for {name} to show instead of its built-in one. Empty: the built-in one.",
              effect=f"the next time you switch {name} on", group="Theme overrides",
              tip="Kept in your own settings only, so a picture you add is never part of hyprdots itself.")
      for key, name in _OVERRIDES if key != "none"],
    *[Setting(THEME, "theme", f"role_{key}", label, "palette", slot, help_, effect=THEME_EFFECT, group="Large panels")
      for key, label, help_, slot in _ROLES if _ROLE_GROUPS[key] == "Large panels"],
    Setting(THEME, "theme", "base_opacity", "Large panel opacity", "int", 90,
            "How solid the notification centre and launchers are. Lower lets the desktop show through.",
            lo=30, hi=100, step=5, unit="%", effect=THEME_EFFECT, group="Large panels"),
    *[Setting(THEME, "theme", f"role_{key}", label, "palette", slot, help_, effect=THEME_EFFECT, group="Bar and cards")
      for key, label, help_, slot in _ROLES if _ROLE_GROUPS[key] == "Bar and cards"],
    Setting(THEME, "theme", "surface_opacity", "Bar panel opacity", "int", 80,
            "How solid the bar's panels are. Lower lets the wallpaper show through.", lo=0, hi=100, step=5, unit="%",
            effect=THEME_EFFECT, group="Bar and cards"),
    *[Setting(THEME, "theme", f"role_{key}", label, "palette", slot, help_, effect=THEME_EFFECT, group="Highlights")
      for key, label, help_, slot in _ROLES if _ROLE_GROUPS[key] == "Highlights"],
    Setting(THEME, "theme", "bar_style", "Bar style", "choice", "islands",
            "The shape of the bar: separate panels, one strip, a floating bar, a pill per module, or no background.",
            choices=BAR_STYLES, effect=THEME_EFFECT, group="Bar style",
            tip="Islands: three rounded panels (left, centre, right). Solid strip: one full-width bar. Floating bar: one "
                "rounded bar with a gap around it. Bubbles: every module in its own pill. Minimal: just the icons and text "
                "over your wallpaper."),
    Setting(THEME, "theme", "bar_font", "Font", "font", "CaskaydiaCove Nerd Font",
            "Used by the bar, notifications and launchers. Nerd Fonts are listed first: they include icons.",
            effect=THEME_EFFECT, group="Font",
            tip="Any font works: the bar's icons fall back to CaskaydiaCove Nerd Font when your font has none."),
    Setting(THEME, "theme", "bar_font_size", "Bar font size", "int", 15, "Size of the bar's text and icons.",
            lo=9, hi=24, unit="px", effect=THEME_EFFECT, group="Font"),
    # Apps (GTK): the defaults are what GTK uses now (Store.default), so saving the page never changes them by surprise
    Setting(THEME, "theme", "gtk_colours", "Colour apps from the theme", "bool", True,
            "Thunar, the settings window, file dialogs and other GTK apps take the large panel colours and the accent.",
            effect=THEME_EFFECT, group="Apps",
            tip="Dark or light follows the large panel colour. GTK 3 apps such as Thunar need the adw-gtk-theme package "
                "(sudo pacman -S adw-gtk-theme); GTK 4 apps follow without it. Apps that are already open pick up new "
                "colours when you restart them. Turn this off to use an installed GTK theme instead."),
    Setting(THEME, "theme", "gtk_theme", "App style", "choice", "Adwaita",
            "The installed GTK theme to use when apps are not coloured from the theme.",
            effect=THEME_EFFECT, group="Apps"),
    Setting(THEME, "theme", "app_font", "App font", "font", "Adwaita Sans", "Font for the text in GTK apps.",
            effect=THEME_EFFECT, group="Apps"),
    Setting(THEME, "theme", "app_font_size", "App font size", "int", 11, "Text size in GTK apps (11 is normal).",
            lo=6, hi=24, unit="pt", effect=THEME_EFFECT, group="Apps"),
    Setting(THEME, "theme", "icons", "Icons", "choice", "Adwaita", "Icon set used in file managers and dialogs.",
            effect=THEME_EFFECT, group="Apps"),
    Setting(THEME, "theme", "cursor", "Mouse cursor", "choice", "Adwaita", "Pointer theme.",
            effect=THEME_EFFECT, group="Apps"),
    Setting(THEME, "theme", "cursor_size", "Cursor size", "int", 24, "Pointer size in pixels (24 is normal).",
            lo=8, hi=128, unit="px", effect=THEME_EFFECT, group="Apps"),
    # ---- Cloud drives (rclone mount flags, see cloud.mount_flags) ----------------------------------------------
    Setting(CLOUD, "cloud", "cache_mode", "File cache", "choice", "full",
            "Keep a local copy of what you open (faster), or stream every file from the server (nothing kept on this PC).",
            choices=CACHE_MODES, effect=CLOUD_EFFECT, group="How files are opened",
            tip="Keep a local copy: only the parts of a file you actually read are downloaded, then kept on disk. Opening it "
                "again, scrubbing back in a video or jumping around a zip is instant, and recently opened files still open "
                "offline. Uses up to the cache size below on this PC.\n\n"
                "Stream from the server: nothing you read is kept. Every open downloads again, seeking waits on the server, and "
                "nothing opens offline. Files you save are still staged briefly before upload, so saving stays safe.\n\n"
                "Either way, browsing folders and opening Thunar are equally fast, and thumbnails are only made once."),
    Setting(CLOUD, "cloud", "cache_size_gb", "Cache size per drive", "int", 10,
            "Most disk space each drive's local copies may use. Only used when keeping a local copy.",
            lo=1, hi=500, unit="GB", effect=CLOUD_EFFECT, group="How files are opened",
            tip="When the cache is full, the files you opened longest ago are removed first. Bigger keeps more of what you use "
                "instant; smaller saves disk space. Files still waiting to upload are never removed."),
    Setting(CLOUD, "cloud", "cache_days", "Keep cached files for", "int", 30,
            "Local copies not opened for this long are removed. Only used when keeping a local copy.",
            lo=1, hi=365, unit="days", effect=CLOUD_EFFECT, group="How files are opened",
            tip="Short (a day or two) means little stays on this PC, but files you come back to next week download again. "
                "Long keeps them instant, up to the cache size."),
    # ---- Hyprdots (default apps are read by keybinds.lua through user_overrides.lua) ---------------------------
    Setting(HYPRDOTS, "hyprdots", "terminal", "Terminal", "text", "ghostty", "Opened by Super+T.", allow_custom=True,
            effect="when Hyprland reloads", group="Default apps"),
    Setting(HYPRDOTS, "hyprdots", "file_manager", "File manager", "text", "thunar", "Opened by Super+E and Super+Shift+E (cloud drives).", allow_custom=True,
            effect="when Hyprland reloads", group="Default apps"),
    Setting(HYPRDOTS, "hyprdots", "browser", "Web browser", "text", "zen-browser", "Opened by Super+B.", allow_custom=True,
            effect="when Hyprland reloads", group="Default apps"),
    Setting(HYPRDOTS, "hyprdots", "store", "App store", "text", "flatpak run io.github.kolunmi.Bazaar", "Opened by Super+A.", allow_custom=True,
            effect="when Hyprland reloads", group="Default apps"),
    # Its own section: everything in [hyprdots] is passed to keybinds.lua as a default app
    Setting(HYPRDOTS, "look", "super_logo", "Super key shown as", "choice", "arch",
            "How the Super (Windows) key is drawn in the keybind cheatsheet (Super+K).", choices=SUPER_LOGOS,
            effect="next time the cheatsheet opens", group="Keybind cheatsheet"),
]

# Installed programs suggested for each default app (only those that exist are offered)
APP_CANDIDATES = {
    "terminal": ["ghostty", "kitty", "alacritty", "foot", "wezterm", "konsole", "gnome-terminal", "xterm"],
    "file_manager": ["thunar", "nautilus", "dolphin", "pcmanfm", "nemo", "yazi"],
    "browser": ["zen-browser", "firefox", "chromium", "google-chrome-stable", "brave", "librewolf", "vivaldi"],
    "store": ["flatpak run io.github.kolunmi.Bazaar", "gnome-software", "pamac-manager", "plasma-discover", "cosmic-store"],
}

# Choices read from what is installed: setting id -> gtktheme function listing them
INSTALLED_CHOICES = {"theme.gtk_theme": "themes", "theme.icons": "icon_themes", "theme.cursor": "cursor_themes"}
# Apps settings whose default is what GTK uses now: setting id -> key of gtktheme.current() (font split in two)
GTK_NOW = {"theme.gtk_theme": "theme", "theme.icons": "icons", "theme.cursor": "cursor", "theme.cursor_size": "cursor_size",
           "theme.app_font": "font", "theme.app_font_size": "font_size"}


def _assistant_modes() -> list[tuple[str, str]]:
    """(name, blurb) of every assistant mode besides local: the built-in ones, then any in private_modes/.
    Private modes are only read as text (their name and blurb), never run."""
    import importlib.util
    import os
    import re
    from pathlib import Path
    folder = Path(__file__).resolve().parents[2] / "assistant"
    found: list[tuple[str, str]] = []
    try:
        spec = importlib.util.spec_from_file_location("hyprsettings_agent_modes", folder / "agent_modes.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        found += [(k, m["blurb"]) for k, m in module.MODES.items() if k != "local"]
    except Exception:
        found += [("external", "A supporting technician for IT work away from this PC."),
                  ("gaming", "Advice for the game you name.")]
    state = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local/state")
    if (state / "hypr_agent" / "dnd" / "campaign.json").exists():  # a hidden mode gets a row once it has been found
        found.append(("dnd", "The Dungeon Master."))
    for path in sorted((folder / "private_modes").glob("[!_]*.py")):
        try:
            text = path.read_text(errors="replace")
        except OSError:
            continue
        name = re.search(r'["\']name["\']\s*:\s*["\']([a-z0-9_-]+)["\']', text)
        blurb = re.search(r'["\']blurb["\']\s*:\s*"([^"]*)"', text)
        if name and name[1] not in {n for n, _ in found}:
            found.append((name[1], blurb[1] if blurb else ""))
    return found


def _mode_model_settings() -> list[Setting]:
    return [Setting(ASSISTANT, "assistant_modes", name, f"{name.capitalize()} mode model", "mode_model", "",
                    f"Answers in /mode {name}. Keep the chat model, or pick another that suits this mode better.",
                    group="Models", tip=f"{blurb}\n\nA different model is loaded when you switch to this mode, so the "
                    "first answer after switching takes a little longer.")
            for name, blurb in _assistant_modes()]


_after = next(i for i, s in enumerate(SETTINGS) if s.id == "assistant.vision_model") + 1
SETTINGS[_after:_after] = _mode_model_settings()

BY_ID = {s.id: s for s in SETTINGS}


def for_page(page: str) -> list[Setting]:
    return [s for s in SETTINGS if s.page == page]
