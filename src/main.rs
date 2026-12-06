use std::io::Read;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("statusline") => {
            let mut s = String::new();
            // Tope de 1 MB: la entrada real de Claude Code ocupa unos pocos KB.
            let _ = std::io::stdin().take(1_000_000).read_to_string(&mut s);
            if let Some(t) = medidor_ia::guardar_statusline(&s) {
                println!("{t}");
            }
        }
        None | Some("leer") => println!("{}", medidor_ia::leer()),
        Some(otro) => {
            eprintln!("uso: medidor-ia [leer|statusline]  (recibido: {otro})");
            std::process::exit(2);
        }
    }
}
