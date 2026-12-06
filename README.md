# medidor-ia

Muestra el uso restante de **Claude Code** y **Codex** (ventanas de 5 horas y 7 días) en la barra del sistema. Pequeño binario en Rust, **sin claves API**: solo lee datos locales.

## Cómo funciona

- **Claude Code:** el subcomando `statusline` se configura como `statusLine` en los ajustes de Claude Code. Recibe los `rate_limits` que Claude Code le entrega y los guarda en una caché local (`~/.medidor-ia/claude.json`).
- **Codex:** `leer` busca el último registro de límites en las sesiones locales de `~/.codex/sessions`. No lee credenciales.
- `leer` imprime un JSON con ambos datos. Un indicador (extensión de GNOME, bandeja de Windows…) lo ejecuta cada pocos minutos y lo dibuja.

No hace ninguna petición de red ni lee archivos de credenciales.

## Uso

```bash
cargo build --release
./target/release/medidor-ia leer          # JSON con el uso de Claude y Codex
./target/release/medidor-ia statusline    # para usar como statusLine de Claude Code
```

Bandeja del sistema de Windows (opcional):

```bash
cargo build --release --features bandeja
```

Consumo medido en Linux: unos 3 MB de RAM pico, menos de 10 ms de CPU por ejecución y un binario de unos 400 KB. No deja procesos residentes.

## Estado

Proyecto en desarrollo. Probado en Linux (GNOME); la bandeja de Windows está pendiente de pruebas. Las contribuciones son bienvenidas.

## Licencia

MIT
