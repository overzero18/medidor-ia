#!/usr/bin/env bash
# Desinstala medidor-ia. Solo borra lo que instaló install.sh.
set -euo pipefail
UUID="medidor-ia@overzero18"
command -v gnome-extensions >/dev/null && gnome-extensions disable "$UUID" 2>/dev/null || true
rm -rf "$HOME/.local/share/medidor-ia" "$HOME/.local/share/gnome-shell/extensions/$UUID" "$HOME/.medidor-ia"
echo "Desinstalado. Quita también la entrada \"statusLine\" de ~/.claude/settings.json si la añadiste."
