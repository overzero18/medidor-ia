//! Lector de solo lectura de los límites de uso de Claude Code y Codex.
//! Sin API ni credenciales: Claude se lee de la caché que escribe `statusline`;
//! Codex, de los eventos `rate_limits` de sus sesiones locales.

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const COLA_CODEX: u64 = 3_000_000;
/// Tope de lectura de la caché propia (en bytes); es un archivo de unos 200 bytes.
const MAX_CACHE: u64 = 65_536;

/// Lee como mucho `max` bytes de un archivo de texto, para no cargar archivos enormes en memoria.
fn leer_acotado(p: &Path, max: u64) -> Option<String> {
    let mut s = String::new();
    fs::File::open(p).ok()?.take(max).read_to_string(&mut s).ok()?;
    Some(s)
}
const SESIONES_CODEX: usize = 8;

pub fn ahora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
}

pub fn cache_claude() -> Option<PathBuf> {
    home().map(|h| h.join(".medidor-ia").join("claude.json"))
}

fn ventana(pct: Option<f64>, resets: Option<i64>, ahora: i64) -> Value {
    match pct {
        None => Value::Null,
        Some(p) => {
            let vencida = resets.map_or(false, |r| r < ahora);
            json!({ "pct": if vencida { 0.0 } else { p }, "resets": resets, "reiniciada": vencida })
        }
    }
}

fn campos(v: &Value, pct: &str, resets: &str) -> (Option<f64>, Option<i64>) {
    (v.get(pct).and_then(Value::as_f64), v.get(resets).and_then(Value::as_f64).map(|r| r as i64))
}

pub fn claude(ahora: i64) -> Value {
    let Some(ruta) = cache_claude() else { return Value::Null };
    let Some(txt) = leer_acotado(&ruta, MAX_CACHE) else { return Value::Null };
    let Ok(d) = serde_json::from_str::<Value>(&txt) else { return Value::Null };
    let rl = d.get("rate_limits").cloned().unwrap_or(Value::Null);
    let (fp, fr) = campos(rl.get("five_hour").unwrap_or(&Value::Null), "used_percentage", "resets_at");
    let (sp, sr) = campos(rl.get("seven_day").unwrap_or(&Value::Null), "used_percentage", "resets_at");
    json!({ "ts": d.get("ts"), "five": ventana(fp, fr, ahora), "seven": ventana(sp, sr, ahora) })
}

fn mtime(p: &Path) -> f64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

fn subdirs(p: &Path) -> Vec<PathBuf> {
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

fn sesiones_codex(home: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for a in subdirs(&home.join(".codex").join("sessions")) {
        for m in subdirs(&a) {
            for d in subdirs(&m) {
                for e in fs::read_dir(&d).into_iter().flatten().flatten() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if n.starts_with("rollout-") && n.ends_with(".jsonl") {
                        v.push(e.path());
                    }
                }
            }
        }
    }
    v.sort_by(|a, b| mtime(b).partial_cmp(&mtime(a)).unwrap_or(std::cmp::Ordering::Equal));
    v.truncate(SESIONES_CODEX);
    v
}

fn cola(p: &Path) -> Option<String> {
    let mut f = fs::File::open(p).ok()?;
    let tam = f.seek(SeekFrom::End(0)).ok()?;
    f.seek(SeekFrom::Start(tam.saturating_sub(COLA_CODEX))).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

pub fn codex(ahora: i64) -> Value {
    let Some(h) = home() else { return Value::Null };
    for fich in sesiones_codex(&h) {
        let Some(txt) = cola(&fich) else { continue };
        for l in txt.lines().rev() {
            if !l.contains("\"rate_limits\"") {
                continue;
            }
            let Ok(p) = serde_json::from_str::<Value>(l) else { continue };
            let pl = p.get("payload").unwrap_or(&p);
            let Some(rl) = pl.get("rate_limits") else { continue };
            let Some(pr) = rl.get("primary").filter(|v| !v.is_null() && v.as_object().map_or(true, |o| !o.is_empty())) else { continue };
            let se = rl.get("secondary").cloned().unwrap_or(Value::Null);
            let (fp, fr) = campos(pr, "used_percent", "resets_at");
            let (sp, sr) = campos(&se, "used_percent", "resets_at");
            return json!({
                "ts": mtime(&fich), "plan": rl.get("plan_type"),
                "five": ventana(fp, fr, ahora), "seven": ventana(sp, sr, ahora)
            });
        }
    }
    Value::Null
}

pub fn leer() -> Value {
    let a = ahora();
    json!({ "ahora": a, "claude": claude(a), "codex": codex(a) })
}

/// Escribe el archivo accesible solo por el usuario (carpeta 0700, archivo 0600 en Unix).
fn escribir_privado(dir: &Path, ruta: &Path, datos: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(ruta)?;
        return f.write_all(datos);
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        let mut f = fs::File::create(ruta)?;
        f.write_all(datos)
    }
}

/// Guarda en la caché los límites que Claude Code entrega por stdin a `statusLine`.
/// Devuelve el texto corto para la línea de estado.
pub fn guardar_statusline(entrada: &str) -> Option<String> {
    let d: Value = serde_json::from_str(entrada).ok()?;
    // Sin límites (p. ej. sesión recién abierta) se conserva el último dato guardado.
    let limites = d.get("rate_limits")?;
    let hay_datos = ["five_hour", "seven_day"]
        .iter()
        .any(|v| limites.pointer(&format!("/{v}/used_percentage")).and_then(Value::as_f64).is_some());
    if !hay_datos {
        return None;
    }
    let ruta = cache_claude()?;
    let dir = ruta.parent()?;
    fs::create_dir_all(dir).ok()?;
    let cache = json!({
        "ts": ahora(),
        "rate_limits": limites,
        "modelo": d.pointer("/model/display_name"),
    });
    let tmp = dir.join("claude.json.tmp");
    escribir_privado(dir, &tmp, cache.to_string().as_bytes()).ok()?;
    fs::rename(&tmp, &ruta).ok()?;
    d.pointer("/rate_limits/five_hour/used_percentage")
        .and_then(Value::as_f64)
        .map(|f| format!("5h: {}%", f as i64))
}

// ---- Texto para interfaces (bandeja) ----

pub fn pct(v: &Value, ventana: &str) -> Option<f64> {
    v.get(ventana)?.get("pct")?.as_f64()
}

pub fn fmt_pct(p: Option<f64>) -> String {
    p.map_or("–".to_string(), |p| format!("{}%", p.round() as i64))
}

pub fn fmt_reinicio(v: &Value, ventana: &str, ahora: i64) -> String {
    let Some(r) = v.get(ventana).and_then(|w| w.get("resets")).and_then(Value::as_i64) else {
        return String::new();
    };
    let s = r - ahora;
    if s <= 0 {
        return " (reiniciado)".into();
    }
    let (h, m) = (s / 3600, (s % 3600) / 60);
    if h >= 24 { format!(" (reinicia en {} d {} h)", h / 24, h % 24) } else { format!(" (reinicia en {h} h {m} min)") }
}

pub fn tooltip(d: &Value) -> String {
    format!("Claude {} · Codex {} (5 h)", fmt_pct(pct(&d["claude"], "five")), fmt_pct(pct(&d["codex"], "five")))
}

/// Líneas informativas del menú: (Claude 5 h, Claude semanal, Codex 5 h, Codex semanal).
pub fn lineas(d: &Value) -> Vec<String> {
    let a = ahora();
    let mut v = Vec::new();
    for (nombre, clave) in [("Claude", "claude"), ("Codex", "codex")] {
        let b = &d[clave];
        if b.is_null() {
            v.push(format!("{nombre}: sin datos"));
            continue;
        }
        v.push(format!("{nombre} 5 h: {}{}", fmt_pct(pct(b, "five")), fmt_reinicio(b, "five", a)));
        v.push(format!("{nombre} semanal: {}{}", fmt_pct(pct(b, "seven")), fmt_reinicio(b, "seven", a)));
    }
    v
}

/// Color de la barra según el porcentaje usado.
pub fn color(p: Option<f64>) -> [u8; 3] {
    match p {
        None => [120, 120, 120],
        Some(p) if p >= 85.0 => [220, 60, 50],
        Some(p) if p >= 60.0 => [235, 170, 40],
        _ => [60, 180, 90],
    }
}

/// Icono RGBA 32x32: dos barras verticales (Claude a la izquierda, Codex a la derecha).
pub fn icono_rgba(claude: Option<f64>, codex: Option<f64>) -> Vec<u8> {
    const N: usize = 32;
    let mut px = vec![0u8; N * N * 4];
    let mut poner = |x: usize, y: usize, c: [u8; 3]| {
        let i = (y * N + x) * 4;
        px[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    };
    for (x0, p) in [(3usize, claude), (18usize, codex)] {
        for y in 2..30 {
            for x in x0..x0 + 11 {
                poner(x, y, [45, 45, 50]);
            }
        }
        if let Some(p) = p {
            let alto = ((24.0 * p.clamp(0.0, 100.0) / 100.0).round() as usize).max(1);
            for y in (28 - alto)..28 {
                for x in x0 + 1..x0 + 10 {
                    poner(x, y, color(Some(p)));
                }
            }
        }
    }
    px
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn icono_tiene_tamano_correcto_y_colores() {
        assert_eq!(icono_rgba(Some(50.0), None).len(), 32 * 32 * 4);
        assert_eq!(color(Some(90.0)), [220, 60, 50]);
        assert_eq!(color(Some(70.0)), [235, 170, 40]);
        assert_eq!(color(Some(10.0)), [60, 180, 90]);
    }

    #[test]
    fn textos_con_y_sin_datos() {
        let d = json!({"claude": {"five": {"pct": 9.4, "resets": ahora() + 5400}, "seven": null}, "codex": null});
        assert_eq!(tooltip(&d), "Claude 9% · Codex – (5 h)");
        let l = lineas(&d);
        assert!(l[0].starts_with("Claude 5 h: 9% (reinicia en 1 h"), "{l:?}");
        assert_eq!(l[2], "Codex: sin datos");
    }

    #[test]
    fn statusline_ignora_entrada_invalida() {
        assert!(guardar_statusline("no es json").is_none());
    }
}
