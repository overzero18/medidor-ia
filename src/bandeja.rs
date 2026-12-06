//! Bandeja del sistema (Windows). Sin consola; refresca cada 7 minutos leyendo solo archivos locales.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::time::{Duration, Instant};
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

const INTERVALO: Duration = Duration::from_secs(7 * 60);

struct Menus {
    menu: Menu,
    actualizar: MenuItem,
    salir: MenuItem,
}

fn construir(d: &serde_json::Value) -> Menus {
    let menu = Menu::new();
    for l in medidor_ia::lineas(d) {
        let _ = menu.append(&MenuItem::new(l, false, None));
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    let actualizar = MenuItem::new("Actualizar ahora", true, None);
    let salir = MenuItem::new("Salir", true, None);
    let _ = menu.append(&actualizar);
    let _ = menu.append(&salir);
    Menus { menu, actualizar, salir }
}

fn icono(d: &serde_json::Value) -> Icon {
    let rgba = medidor_ia::icono_rgba(medidor_ia::pct(&d["claude"], "five"), medidor_ia::pct(&d["codex"], "five"));
    Icon::from_rgba(rgba, 32, 32).expect("icono válido")
}

fn main() {
    let datos = medidor_ia::leer();
    let mut menus = construir(&datos);
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menus.menu.clone()))
        .with_tooltip(medidor_ia::tooltip(&datos))
        .with_icon(icono(&datos))
        .build()
        .expect("no se pudo crear el icono de la bandeja");

    let event_loop = EventLoopBuilder::new().build();
    let mut proximo = Instant::now() + INTERVALO;

    event_loop.run(move |_evento: Event<'_, ()>, _, flujo| {
        *flujo = ControlFlow::WaitUntil(proximo);
        let mut refrescar = Instant::now() >= proximo;
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == *menus.salir.id() {
                *flujo = ControlFlow::Exit;
                return;
            }
            if ev.id == *menus.actualizar.id() {
                refrescar = true;
            }
        }
        if refrescar {
            let d = medidor_ia::leer();
            menus = construir(&d);
            let _ = tray.set_icon(Some(icono(&d)));
            let _ = tray.set_tooltip(Some(medidor_ia::tooltip(&d)));
            tray.set_menu(Some(Box::new(menus.menu.clone())));
            proximo = Instant::now() + INTERVALO;
            *flujo = ControlFlow::WaitUntil(proximo);
        }
    });
}
