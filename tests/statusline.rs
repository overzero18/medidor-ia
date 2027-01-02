use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn statusline(home: &Path, entrada: &str) {
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_medidor-ia"))
        .arg("statusline")
        .env("HOME", home)
        .env("USERPROFILE", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    hijo.stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    assert!(hijo.wait().unwrap().success());
}

#[test]
fn entrada_sin_limites_conserva_el_ultimo_dato() {
    let home = std::env::temp_dir().join(format!("medidor-ia-prueba-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let cache = home.join(".medidor-ia").join("claude.json");

    statusline(
        &home,
        r#"{"rate_limits":{"five_hour":{"used_percentage":40}}}"#,
    );
    let antes = std::fs::read_to_string(&cache).unwrap();
    for entrada in ["{}", r#"{"rate_limits":null}"#, r#"{"rate_limits":{}}"#] {
        statusline(&home, entrada);
        assert_eq!(std::fs::read_to_string(&cache).unwrap(), antes, "{entrada}");
    }
    std::fs::remove_dir_all(&home).unwrap();
}
