# Seguridad y privacidad

medidor-ia está diseñado para tocar lo mínimo posible. Puedes comprobarlo todo: son unos cientos de líneas de Rust.

## Qué hace

- **`statusline`**: lee de la entrada estándar el JSON que Claude Code entrega a `statusLine` y guarda **solo** los límites de uso (`rate_limits`) y el nombre del modelo en `~/.medidor-ia/claude.json`. El resto (rutas, directorio de trabajo, conversación) se descarta.
- **`leer`**: lee esa caché y busca en `~/.codex/sessions` los eventos `rate_limits` más recientes de Codex. Solo extrae los porcentajes y las horas de reinicio.

## Qué NO hace

- **No usa la red.** No hay dependencias de red ni peticiones. Verifícalo con `grep -rE "TcpStream|http|reqwest" src/`.
- **No lee credenciales** (`~/.codex/auth.json`, `~/.claude.json`, claves SSH…).
- **No usa claves API ni tokens.**
- **No ejecuta otros programas** ni descarga binarios.
- **No modifica tus ajustes de Claude Code.** `install.sh` solo te muestra la línea `statusLine` para que la añadas tú.
- **No requiere `sudo`** y se instala solo en tu carpeta personal.

## Datos que guarda

Un único archivo, `~/.medidor-ia/claude.json`, con permisos `600` dentro de una carpeta `700` (solo tu usuario). Contiene porcentajes de uso, horas de reinicio y el nombre del modelo.

## Recomendaciones

- Compílalo tú mismo (`./install.sh`) y revisa el código antes. Las dependencias están fijadas con `Cargo.lock` (`--locked`).
- Los binarios de Windows de la sección *Actions* se compilan en GitHub a partir de este código; si prefieres no fiarte, compílalo en tu equipo.

## Reportar un problema de seguridad

Abre un *security advisory* privado en la pestaña **Security** del repositorio. Por favor, no publiques detalles hasta que esté corregido.
