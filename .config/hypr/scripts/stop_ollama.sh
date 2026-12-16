#!/usr/bin/env bash
# Stops Ollama however it was started: its systemd service (system or user), or a plain `ollama serve`.
# A running service is stopped through systemd, since killing its process only makes systemd start it again.

if systemctl --user is-active --quiet ollama.service 2>/dev/null; then
    systemctl --user stop ollama.service && echo "Ollama (user service) stopped."
elif systemctl is-active --quiet ollama.service 2>/dev/null; then
    sudo systemctl stop ollama.service && echo "Ollama service stopped."
# The exact command line, so an editor or a grep that mentions "ollama serve" is left alone
elif pkill -x -f "ollama serve" 2>/dev/null || pkill -x -f "/usr/bin/ollama serve" 2>/dev/null; then
    echo "Ollama server stopped."
else
    echo "Ollama is not running."
fi
