#!/usr/bin/env bash
# Instala medidor-ia COMPILANDO el código de este repositorio en tu equipo.
# No descarga binarios, no usa sudo, no usa red salvo el `cargo build` de las
# dependencias fijadas en Cargo.lock, y NO modifica tus ajustes de Claude Code.
set -euo pipefail

[ "$(id -u)" -ne 0 ] || { echo "No lo ejecutes como root." >&2; exit 1; }
command -v cargo >/dev/null || { echo "Falta Rust: https://rustup.rs" >&2; exit 1; }

AQUI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DESTINO="$HOME/.local/share/medidor-ia"
UUID="medidor-ia@overzero18"
EXT="$HOME/.local/share/gnome-shell/extensions/$UUID"

cd "$AQUI"
cargo build --release --locked
install -d -m 700 "$DESTINO"
install -m 755 target/release/medidor-ia "$DESTINO/medidor-ia"
echo "Binario instalado en $DESTINO/medidor-ia"

if command -v gnome-extensions >/dev/null; then
    install -d -m 755 "$EXT"
    install -m 644 extension/metadata.json extension/extension.js extension/stylesheet.css "$EXT/"
    install -d -m 755 "$EXT/icons"
    install -m 644 extension/icons/* "$EXT/icons/"
    echo "Extensión de GNOME copiada. Cierra sesión y vuelve a entrar, luego ejecuta:"
    echo "  gnome-extensions enable $UUID"
fi

cat <<MSG

Último paso (manual, para que decidas tú): añade esto a ~/.claude/settings.json
para que Claude Code entregue sus límites al medidor:

  "statusLine": { "type": "command", "command": "$DESTINO/medidor-ia statusline" }
MSG
