#!/usr/bin/env bash
# Show/hide the PC assistant as a scratchpad. The first press starts it; later presses
# toggle its special workspace, so the running chat (history, attachments) is kept.
# The assistant is optional: ~/.config/hypr/assistant/setup.sh turns it on or off.
#   assistant-toggle.sh                  show or hide it
#   assistant-toggle.sh --ask "question"  show it and ask (the launcher's "! question"); it never hides it
class="com.hyprdots.assistant"
state="${XDG_STATE_HOME:-$HOME/.local/state}/hypr_agent"
assistant="$HOME/.config/hypr/assistant"

if [[ -e "$state/disabled" ]]; then
    notify-send -a "Hearthling" "Hearthling is turned off" "Run $assistant/setup.sh to enable it."
    exit 0
fi
if ! command -v ollama >/dev/null 2>&1 || ! python3 -c "import ollama" 2>/dev/null; then
    notify-send -a "Hearthling" "Hearthling is not set up" "Run $assistant/setup.sh to install it."
    exit 1
fi

ask=()
[[ "${1:-}" == --ask ]] && ask=(--ask "${2:-}")

if [[ ${#ask[@]} -gt 0 ]]; then
    # Shown, not toggled: the question should never hide it
    if ! hyprctl monitors -j 2>/dev/null | grep -q '"name": "special:agent"'; then
        hyprctl dispatch 'hl.dsp.workspace.toggle_special("agent")' >/dev/null
    fi
    if ! python3 "$assistant/hypr_assistant_app.py" --check 2>/dev/null; then
        # The terminal interface takes no question from outside: it goes on the clipboard instead
        printf '%s' "${2:-}" | wl-copy
        notify-send -a "Hearthling" "Your question is on the clipboard" "Paste it into Hearthling with Ctrl+Shift+V"
        hyprctl clients | grep -q "class: $class\$" && exit 0
        exec ghostty --class="$class" --title="Hearthling" -e python3 "$assistant/hypr_agent.py"
    fi
    # When it is already open, this second copy only hands the question to it and leaves
    exec python3 "$assistant/hypr_assistant_app.py" "${ask[@]}"
fi

if hyprctl clients | grep -q "class: $class\$"; then
    hyprctl dispatch 'hl.dsp.workspace.toggle_special("agent")'
else
    # Its window opens on this special workspace (window_rules.lua), which is hidden until shown: the first press would seem to do nothing
    hyprctl dispatch 'hl.dsp.workspace.toggle_special("agent")' >/dev/null
    if python3 "$assistant/hypr_assistant_app.py" --check 2>/dev/null; then
        # The GTK app ([assistant] interface = "app"); its app id is the same class, so the scratchpad rule applies
        exec python3 "$assistant/hypr_assistant_app.py"
    fi
    exec ghostty --class="$class" --title="Hearthling" -e python3 "$assistant/hypr_agent.py"
fi
