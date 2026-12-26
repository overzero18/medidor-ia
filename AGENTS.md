# medidor-ia

Uso restante de Claude Code y Codex en la barra: binario Rust y extensión de GNOME (`extension/`). **El repositorio es público.**

## Antes de editar

Leer `SECURITY.md`: sin red, sin claves y sin leer credenciales.

## Comandos

```sh
cargo test --locked
cargo build --release --locked
```

- `cargo fmt --check` falla hoy en el código existente: no reformatear de paso.
- No ejecutar `install.sh` ni cambiar ajustes de Claude Code sin permiso.
- Los cambios de la extensión requieren cerrar sesión para probarse en Wayland.

## Seguridad y publicación

- `git status --short` antes de editar; no descartar cambios ajenos.
- Sin secretos, datos reales, rutas personales, IP ni nombres de equipo en archivos, ejemplos o commits.
- No instalar dependencias ni usar `sudo` sin permiso. No tocar el fondo de pantalla.
- Commit y push solo si el propietario lo pide, como `overzero18` con correo noreply y sin coautoría.
- Distinguir lo comprobado de lo no ejecutado.
