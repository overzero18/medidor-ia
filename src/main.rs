use std::io::Read;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("statusline") => {
            let mut s = String::new();
            let _ = std::io::stdin().read_to_string(&mut s);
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
