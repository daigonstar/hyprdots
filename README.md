# <img src="screens/hypr.svg" alt="hypr" width="25" height="25" /> Hyprland Dotfiles <img src="screens/hypr.svg" alt="hypr" width="25" height="25" />

This is the configuration I am currently using for Hyprland
I have tried many dots in the past and I liked them but not ALL of what each one offered so I decided to make my own config
I have borrowed some code from the dots I like (especially JaKoolIt) but have also added my own spin on some things. Borrowed parts keep their own licences: see [THIRD_PARTY.md](THIRD_PARTY.md)

I have also made an install script that should install everything nicely (I even left in the dry-run command just so you can see exactly what it is doing)

I have added some wallpapers I generated (will probably add more as I go)

### **Keybinds**

<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + Space = Launcher  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + Q = Quit app  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + T = Terminal (Ghostty as default)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + C = PC assistant (optional, see below)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + CTRL + C = Clipboard history  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + E = File Manager (Thunar is default)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + B = Browser (the one you choose when installing)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + A = App Store (Bazaar is default)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + N = Refresh waybar  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> SHIFT + N = Launch waybar (used if waybar crashes)  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + W = Launch wallpaper selecter  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + TAB = See all workspaces, with live window pictures  
ALT + TAB = Switch windows  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> + . = Emoji picker  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> SHIFT + C = Pick a colour on screen  
<img src="screens/tux.svg" alt="Tux" width="25" height="25" /> ALT + R = Record this screen (again to stop). <img src="screens/tux.svg" alt="Tux" width="25" height="25" /> ALT + SHIFT + R records an area  
PRINT = Screenshot this screen. CTRL + SHIFT + S a region, CTRL + ALT + S a window  

### Default Desktop
![image](screens/desktop.png)

### Terminal
![image](screens/term.png)

### **JaKoolIt** Wallpaper selector
![image](screens/wall.png)

### App launcher
Super+Space. Type to find an app; it also works out sums (`12*7`, Enter copies the answer), runs commands in your terminal (`> htop`), searches the web (`? arch wiki bluetooth`), asks Hearthling (`! why is my fan loud`, answered in Hearthling's window, with its usual approvals) and offers lock, sleep, log out, reboot and shut down (the last four ask for a second Enter). Apps you open often come first. Nine styles, picked on the settings Launcher page: Categories (a rail of groups beside your apps), Spotlight (just a search pill until you type, or press Down for recent apps), Grid (a full screen library, Alt+letter jumps through the A to Z), Compact (a slim numbered list under the bar, Alt+1 to 9 opens one) Dock (a strip of icons, type to bring up search), and four for fun: Orbit (apps circle the search box and spin round), Carousel (cards flipping past in 3D), Terminal (a glowing green screen) and Bubbles (apps float, the ones you use most biggest and in the middle). Colours and font follow the Theme page.
![image](screens/launcher.png)

### Quick tray
The bar's bell opens one panel, like a phone's: quick settings (Wi-Fi, Bluetooth, do not disturb, stay awake, game mode, recording, night light, system sounds), volume and microphone with a device picker, what is playing, shortcuts, a system monitor with two-minute graphs, drive space with a button to eject USB drives, the batteries of wireless mice and keyboards, and your notifications at the bottom, one line until you click them.

The **Desktop mode** tile switches several things at once: **Gaming** (game mode and do not disturb), **Work** (your work apps), **Focus** (do not disturb and no bar) and back to **Everyday** (a right click). Give each its own apps and wallpaper under `[modes.gaming]`, `[modes.work]` and so on in `user_settings.toml`; `~/.config/hypr/modes/modes.py` explains them.

Anything your PC lacks is left out, so battery, brightness, touchpad and airplane mode only show on a laptop. The same background process (`.config/hypr/tray/`) draws the volume popup, Alt+Tab and the overview, warns when a battery runs low, and puts the PC to sleep at 3%. swaync is still the notification daemon behind it. Notification buttons such as Reply work on the popups, not in the tray.

![image](screens/tray.png)

USB drives mount when you plug them in, with a notification to open them, and drives inside the PC are left alone (`.config/hypr/udiskie.yml`). When a screen comes back, its workspaces return to it.

### Clipboard history
**Super + Ctrl + C** shows what you copied, newest first, pictures as thumbnails. Type to search, **Enter** pastes it into the window you were in, **Shift + Enter** only copies it, **Ctrl + P** pins it so it is never forgotten, and **Delete** removes it. Anything copied while a password manager is open is never kept, and the rest is forgotten after 14 days.

### Emoji picker
**Super + .** opens it. Type to search ("happy" finds 😀), or browse the tabs, which include kaomoji ¯\\\_(ツ)\_/¯ and text symbols (→ ✓ ° ™). **Enter** puts it in the window you were in, **Ctrl + Enter** collects several to put in together, **Ctrl + D** keeps a favourite, and **Ctrl + K** turns the word you typed into that emoji's own shortcut. Skin tones are at the bottom, and **Ctrl + Shift + T** gives one emoji a tone of its own.

### Notes
**Super + I** drops a scratchpad down from the top of the screen you are on, like a drop-down terminal. Each tab is a note, saved as you type, so open tabs are still there after a restart. **Closing a tab deletes its note** (to the bin): notes last as long as their tab. **Ctrl + Shift + S** saves a copy to keep, as Markdown or plain text, anywhere.

- Markdown shows as you type: headings, bold, italic, code, links, quotes and task boxes. Lists carry on when you press Enter.
- **Ctrl + T** new tab, **Ctrl + W** close one, **Ctrl + Tab** or **Alt + 1-9** to move between them, and a middle click closes one.
- **Ctrl + Enter** ticks a box, and **Ctrl + B**, **I**, **1**, **2**, **3** format.
- Escape, the key again or a click outside hides it, and the tabs stay. Pin it to keep it open while you work in other windows.
- `~/.config/hypr/notes/notes.sh --append "text"` adds a line to an Inbox tab from any script, with the window closed.

### Sound
**Super + Shift + A**, a click on the bar's volume, or the speaker button in the quick tray opens Sound, the desktop's audio app (a right click on the bar's volume mutes). It follows the Theme page's colours and updates the moment anything changes.

- **Output**: every output with its volume, mute and port; pick the one you use. **Each output has its own Equaliser**, always on: ten bands and presets (Bass boost, Footsteps, Voice, Music...), for headsets with no EQ of their own too, and the Arctis Game and Chat outputs each get their own. They are WirePlumber smart filters, so the output itself stays the one you pick and turn up and down (one volume), apps that pick an output by name go through its EQ too, and switching outputs from anywhere takes the EQ along. Sliders change the sound at once; Flat turns an output's EQ off; they stay on after a login (`hyprdots-eq` service).
- **Input**: every microphone with its volume, mute and port, a live level, and **Hear yourself** to check how you sound. **Clean microphone** takes out keyboards, fans and background noise (RNNoise, `noise-suppression-for-voice`), as a new input apps can use (`hyprdots-clean-mic` service).
- **Apps**: each app that is playing or recording, its own volume, and which output or microphone it uses.
- **Devices**: each sound card's profile, for example HDMI sound off on a screen you never listen to.
- **Headset**: a wireless gaming headset's battery, whether it is charging, the ChatMix dial and the settings it takes (sidetone, auto power-off, lights...), through [headsetcontrol](https://github.com/Sapd/HeadsetControl). Its battery also shows next to your mouse and keyboard in the quick tray. Headsets like the Arctis 7 never say whether they are charging, so it is worked out from the battery level rising, and **Not charging?** lists what to check.

`~/.config/hypr/audio/audio.sh --page input` opens it on a page (output, input, apps, devices, headset); **Ctrl + 1-5** switch pages.

### Powermenu
Full screen, with a PC (a laptop when a battery is found) in the middle and the options in a ring around it. Arrow keys, the first letter of an option, or the mouse.
![image](screens/power.png)

### Install:

The installer is for **Arch Linux** (it uses `pacman` and `paru`) and sets up everything from a plain Arch install, including Hyprland and the login screen. Run it as your normal user; it asks for `sudo` when needed. It opens a full-screen installer: answer a few questions (keyboard, graphics drivers, browser, extra apps, Hearthling), check the summary, and it does the rest while showing its progress. Try `./hyprinstall.sh --dry-run` first: you get the same screens, and nothing is installed or changed. `--plain` asks in plain text instead.

```bash
git clone https://github.com/daigonstar/hyprdots.git
cd hyprdots
chmod +x hyprinstall.sh
./hyprinstall.sh
```
The installer enables multilib (needed for Steam), auto-detects your GPU (AMD, NVIDIA or Intel) and installs the matching drivers from `install/gpu-<vendor>.txt`. Force the choice with `HYPR_GPU="amd nvidia" ./hyprinstall.sh`. `install/hide.sh` hides unwanted app launcher entries listed in `install/hide.txt`. It also enables the needed services. The PC assistant is optional (see below).
#### What gets installed

`install/required.txt` is the desktop itself. Everything else is your choice: the installer asks which web browser you want, which desktop sync client you want (OpenCloud, Nextcloud, ownCloud for Infinite Scale servers, or none), and offers these groups, none of them needed (`install/apps/`):

| Group | Apps |
|---|---|
| `store` (on by default) | Bazaar, Flatseal |
| `media` | VLC, Spotify, cava |
| `office` | Collabora Office, Obsidian |
| `sharing` | LocalSend, FileZilla, Bitwarden |
| `chat` | Discord, Vesktop, Teams |
| `gaming` | Steam, Lutris, Heroic, Ryujinx, PokeMMO |
| `dev` | Zed, GitHub command line, sif |
| `hardware` | OpenRGB, CoolerControl, Solaar |
| `windows` | WinBoat, Docker, FreeRDP |

Add more any time with `install/apps.sh`. To answer ahead of time, use `HYPR_APPS="gaming chat" HYPR_BROWSER=zen ./hyprinstall.sh --plain` (or `all`, or `none`).

#### Updating

Each update lists what changed, and keeps the list in `~/.local/state/hyprdots/last-update.txt`. Everything follows `main` for now; a tested `stable` branch is planned from version 1.0.

`update.sh` (or `hyprupdate`) leaves your settings alone. Everything the settings app saves is in local files git ignores, and those are never touched, along with any files you added yourself. If you edited a shipped file by hand, your edit is put back on top of the update. If it clashes with the update, the new version goes in and yours is saved in `~/.local/state/hyprdots/update-backups/`, with a notification. If you have commits that are not pushed, the update stops and changes nothing. Updates only add packages the desktop itself needs, never the optional apps.

On a btrfs system the installer offers to keep a copy of the system from before each `pacman` or `paru` run, using snapper and snap-pac. `hyprundo` puts the last run back. It cannot undo an update that changed the kernel, and your home folder is never touched. To turn it on later: `sudo install/snapshots.sh`.

The power service (`install/power.sh`, set up by the installer) applies the Performance page as root. Its heat guard turns CPU boost off, and the graphics card down to its lowest power limit, when either stays too hot for 15 seconds, and tells you so; it puts them back once they have cooled.

A graphics card without its drivers is mentioned at login, and `update.sh` offers to install them.

To test a real install, `install/tests/vm/vm.sh test` takes a blank Arch virtual machine through the installer and two logins. It needs qemu and KVM, not sudo.

### PC assistant (optional)

A local AI helper (Super+C or the bar button) that answers questions about your PC, calendar and the web. It runs through Ollama, so nothing leaves your machine, but it needs a reasonably strong GPU. The installer asks, shows what it detected and recommends a size:

| Tier | Chat model | Vision model | Download | Needs |
| --- | --- | --- | --- | --- |
| `full` | gpt-oss:20b | qwen2.5vl:7b | ~19 GB | 16 GB GPU memory |
| `balanced` | qwen3:8b | qwen2.5vl:3b | ~8 GB | 8 GB GPU memory |
| `light` | qwen3:4b | none | ~3 GB | 4 GB GPU memory, or CPU only (slow) |
| `custom` | any Ollama model | optional | - | - |
| `none` | no assistant | | 0 | |

The assistant is tuned for gpt-oss; smaller models are less reliable with tools. Choosing `none` installs no Ollama and hides the bar button; Super+C shows a hint instead. Change your mind any time:

    ~/.config/hypr/assistant/setup.sh                 # menu
    ~/.config/hypr/assistant/setup.sh --none          # turn it off
    ~/.config/hypr/assistant/setup.sh --tier balanced
    ~/.config/hypr/assistant/setup.sh --model qwen3:14b --vision-model none
    HYPR_ASSISTANT=none ./hyprinstall.sh              # unattended install choice

For web research, `setup.sh` also starts a private [SearXNG](https://docs.searxng.org/) search service in Docker or Podman when either is available (about 150 MB of RAM, idle CPU, 400 MB of disk). It listens on `127.0.0.1:8888`, so only this PC can reach it, and restarts on boot. Public search engines block or throttle scripts, so without it the assistant's searches are much narrower. Skip it with `--no-search`, or remove it later with `docker rm -f searxng`; its config lives in `~/.config/searxng/settings.yml` and is never overwritten.

Your choice is stored in `~/.config/hypr/user_settings.local.toml` (git-ignored). Without a vision model the screenshot and `/paste` features switch themselves off. If your chat model can see images (qwen3.5 can), set the vision model to **Same as chat model** in the settings app (or `vision_model = "same"`): one model does both, so there is no second download and nothing extra to load. The background health monitor is separate and needs no model.

Describe your own machine to the assistant in `~/.config/hypr/assistant/agent_context.md` (hardware, distribution, package manager, things that are deliberately odd). `setup.sh` creates it from the tracked template `agent_context.example.md` the first time and never overwrites it; it is git-ignored, and `update.sh` preserves it.

### Settings app

Click the cog in the quick tray (or run `~/.config/hypr/scripts/settings.sh`) for a settings window where you can change things without editing files. It uses your wallpaper's colours, and on a narrow or rotated screen it shows the page list and the page one at a time. Over SSH, or with `settings.sh --tui`, the same settings open as a terminal app instead.

| Page | What you can change |
| --- | --- |
| User | Your name, your picture (shown on the quick tray and lock screen) and your password |
| Computer | Like "About" and "Rename this PC" on Windows or a Mac: the computer name (with the network name made from it, and its `name.local` address), what kind of device it is and where it is, the specs (model, processor, graphics, memory, drives, system, firmware) with a button to copy them, the date, time zone, setting the time from the internet, keeping the clock in local time beside Windows, and the system language. Changes apply straight away and ask for your password |
| Performance | Full speed, Balanced or Cool and stable for the CPU and graphics card, a heat guard that holds them back when they stay too hot, and the RAM's speed against its rating |
| Assistant | Pick the chat and vision model from the ones you have installed (or download one), thinking effort, memory use, colours, and switch the assistant on or off |
| Assistant Monitor | The assistant's background health checks (not your screens): when to warn about full disks, heat and failed services, and what to ignore |
| Calendar | Add, rename or remove calendars (links stay private) |
| Cloud drives | Google Drive, OneDrive, Dropbox, Nextcloud and other WebDAV accounts shown as folders in Thunar, and whether opened files are kept on this PC (faster) or streamed from the server (nothing stored) |
| Displays | Resolution, refresh rate, scale, rotation and position of each screen (replaces nwg-displays): drag screens on the map and they snap into place; changes apply at once and undo themselves if you do not confirm |
| Workspaces | Which screen each of the ten workspaces opens on, which one each screen starts on, names, always-shown workspaces and an app to open in an empty one, with quick layouts (alternate, split, all on one screen) |
| Window rules | What happens when a window opens: which workspace or screen it goes to, whether it floats or opens fullscreen, and more. Switch off or change the built-in rules, and add your own with a step-by-step wizard. Yours are kept in `window_rules_local.lua` (git-ignored), so updates leave them alone |
| Theme | One look for the desktop, built from your wallpaper: which wallust colour each part of the bar uses (panels, text, accent, workspaces, icons, notifications), panel opacity, the bar's style (islands, solid strip, floating bar, bubbles or minimal), and its font and size. Apps follow too: GTK apps such as Thunar and the settings window take the same colours (dark or light to match), with their icons, mouse cursor and font (this replaces nwg-look) |
| Bar layout | Start from one of five ready-made layouts (Classic, Two sides, Centre pill, Full strip, Bottom dock), put the bar at the top or bottom, drag its modules between left, centre and right, reorder them, or take them off and put them back. Extra modules to add: now playing, keep awake, keyboard layout, disk space, screen brightness and a privacy indicator |
| Power & lock | When the screen locks, when the screens switch off and when the PC goes to sleep, which screens stay on while locked, and the lock screen's look: wallpaper or blurred background, darkening, clock style, size and position, date, username, password line or box, a grace period, with a Preview button |
| Hyprland | Gaps, borders, rounding, blur, dimming and animations; keyboard layout, key repeat and Caps Lock options; mouse acceleration, left-handed buttons and scroll speed; touchpad tapping and clicking; hiding the pointer; and how focus, workspaces and waking the screens behave |
| Keybinds | Change the key combo for any action: click it and press the new combo |
| File types | Which app opens links, pictures, video, PDFs, archives and other kinds of file |
| Hyprdots | Default terminal, file manager, browser and store, which apps start with the desktop, and whether the Super key is drawn as the Arch logo, Tux or the word SUPER |

Every option has a short explanation and says when it takes effect. The Displays, File types and Cloud drives pages apply straight away. On the other pages changes are held until you save: a bar at the bottom says how many are pending, with **Save** (Ctrl+S) and **Discard**, and changed options are marked *unsaved*. Your choices are saved to `~/.config/hypr/user_settings.local.toml` (and `user_overrides.lua` for the Hyprland look and apps); both are git-ignored, so updating the dotfiles never undoes them. The shared `user_settings.toml` only holds the defaults. Options you have changed are marked *custom*, with an undo button to go back to the default.

### User settings

The settings app edits these files for you; you can also edit `~/.config/hypr/user_settings.toml` (shared defaults) and `~/.config/hypr/user_settings.local.toml` (yours, and it wins) by hand.

Private values go in `~/.config/hypr/user_settings.local.toml` (git-ignored, created by the installer from `user_settings.local.toml.example`). To show Google Calendar events in the clock popup, copy your calendar's *Secret address in iCal format* (Google Calendar → Settings → your calendar → Integrate calendar) into `sources` there, then click the clock.

### Notes

- Zen browser: if you sign in with a returning Mozilla account that has a custom wallpaper, set `zen.urlbar.replace-newtab` to `false` in `about:config`, otherwise the new-tab page will not show again on launch.

### License

MIT, see [LICENSE](LICENSE). The rEFInd theme (`.config/refind`) and the SDDM theme (`SDDM/sugar-dark`) keep their own licenses. The wallpapers were generated by me.
