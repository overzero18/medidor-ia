# medidor-ia

Muestra el uso restante de **Claude Code** y **Codex** (ventanas de 5 horas y semanal) en la barra superior de tu escritorio. Pequeño binario en Rust, **sin claves API, sin red y sin leer credenciales**.

Consumo medido en Linux: unos 3 MB de RAM pico, menos de 10 ms de CPU por ejecución y unos 400 KB de binario. No deja procesos residentes.

> Seguridad primero: lee [SECURITY.md](SECURITY.md) para saber exactamente qué lee, qué guarda y qué no hace.

## Cómo funciona

- **Claude Code:** el subcomando `statusline` se configura como `statusLine` de Claude Code. Recibe sus límites y guarda solo los porcentajes en `~/.medidor-ia/claude.json` (permisos `600`).
- **Codex:** `leer` busca los últimos límites en las sesiones locales de `~/.codex/sessions`. Solo extrae porcentajes y horas de reinicio.
- Un indicador (extensión de GNOME o bandeja de Windows) ejecuta `leer` cada pocos minutos y lo dibuja.

## Requisitos

- [Rust](https://rustup.rs) (`cargo`).
- Linux con **GNOME Shell 50 o 51** para la extensión. En otras versiones, edita `shell-version` en `extension/metadata.json` bajo tu responsabilidad.
- Windows para la bandeja (opcional).

## Instalación en Linux (GNOME)

```bash
git clone https://github.com/overzero18/medidor-ia.git
cd medidor-ia
# Revisa el código y el script antes de ejecutarlo.
./install.sh
```

El script compila el binario con `cargo build --release --locked`, lo copia a `~/.local/share/medidor-ia/` y copia la extensión de GNOME. No usa `sudo` y **no toca tus ajustes de Claude Code**. Al terminar:

1. Cierra sesión y vuelve a entrar (en Wayland es necesario).
2. Activa la extensión: `gnome-extensions enable medidor-ia@overzero18`.
3. Añade esto a `~/.claude/settings.json` (cambia la ruta por la que te muestra el script):

```json
"statusLine": { "type": "command", "command": "/home/TU_USUARIO/.local/share/medidor-ia/medidor-ia statusline" }
```

Los datos de Claude aparecen cuando Claude Code ejecuta su primera línea de estado. Los de Codex, cuando existan sesiones de Codex.

## Instalación en Windows (bandeja, en pruebas)

```bash
cargo build --release --locked --features bandeja
```

Ejecuta `target\release\medidor-ia-bandeja.exe`. Esta parte aún no está probada en un Windows real.

## Desinstalar

```bash
./uninstall.sh
```

Borra el binario, la extensión y la caché. Quita a mano la entrada `statusLine` de `~/.claude/settings.json`.

## Uso desde la terminal

```bash
./target/release/medidor-ia leer          # JSON con el uso de Claude y Codex
./target/release/medidor-ia statusline    # para usar como statusLine de Claude Code
```

## Estado

En desarrollo. Probado en Linux (GNOME 50 y 51). Las contribuciones son bienvenidas.

## Licencia

MIT
