import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import St from 'gi://St';
import Clutter from 'gi://Clutter';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

const INTERVALO_S = 7 * 60; // actualización cada 7 minutos
const ANCHO_BARRA = 220;

function clase(p) { return p >= 85 ? 'medidor-alto' : p >= 60 ? 'medidor-aviso' : 'medidor-ok'; }
function fmtPct(v) { return v ? `${Math.round(v.pct)}%` : '–'; }
function fmtReset(epoch) {
    if (!epoch) return '';
    const s = epoch - Math.floor(Date.now() / 1000);
    if (s <= 0) return 'reiniciado';
    const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60);
    return h >= 24 ? `reinicia en ${Math.floor(h / 24)} d ${h % 24} h` : `reinicia en ${h} h ${m} min`;
}
function fmtHace(ts) {
    if (!ts) return 'sin datos';
    const m = Math.floor((Date.now() / 1000 - ts) / 60);
    return m < 1 ? 'ahora' : m < 60 ? `hace ${m} min` : m < 1440 ? `hace ${Math.floor(m / 60)} h` : `hace ${Math.floor(m / 1440)} d`;
}

export default class MedidorIA extends Extension {
    enable() {
        this._boton = new PanelMenu.Button(0.0, 'Medidor de uso de IA', false);
        this._etiqueta = new St.Label({text: 'IA …', y_align: Clutter.ActorAlign.CENTER});
        this._boton.add_child(this._etiqueta);

        this._seccion = new PopupMenu.PopupMenuSection();
        this._boton.menu.addMenuItem(this._seccion);
        this._boton.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
        const refrescar = new PopupMenu.PopupMenuItem('Actualizar ahora');
        refrescar.connect('activate', () => this._actualizar());
        this._boton.menu.addMenuItem(refrescar);

        Main.panel.addToStatusArea('medidor-ia', this._boton, 0, 'right');
        this._actualizar();
        this._timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, INTERVALO_S, () => {
            this._actualizar();
            return GLib.SOURCE_CONTINUE;
        });
    }

    disable() {
        if (this._timer) { GLib.source_remove(this._timer); this._timer = null; }
        this._boton?.destroy();
        this._boton = null;
        this._etiqueta = null;
        this._seccion = null;
    }

    _actualizar() {
        const binario = GLib.build_filenamev([GLib.get_home_dir(), '.local', 'share', 'medidor-ia', 'medidor-ia']);
        try {
            const proc = new Gio.Subprocess({
                argv: [binario, 'leer'],
                flags: Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE,
            });
            proc.init(null);
            proc.communicate_utf8_async(null, null, (p, res) => {
                try {
                    const [, out] = p.communicate_utf8_finish(res);
                    this._pintar(JSON.parse(out));
                } catch (e) {
                    if (this._etiqueta) this._etiqueta.set_text('IA ?');
                }
            });
        } catch (e) {
            if (this._etiqueta) this._etiqueta.set_text('IA ?');
        }
    }

    _fila(nombre, v) {
        const caja = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style: 'spacing: 2px; padding: 2px 0;'});
        const cab = new St.BoxLayout();
        cab.add_child(new St.Label({text: nombre, style_class: 'medidor-sub', x_expand: true}));
        cab.add_child(new St.Label({text: v ? `${Math.round(v.pct)}%` : 'sin datos'}));
        caja.add_child(cab);
        const barra = new St.Widget({style_class: 'medidor-barra', width: ANCHO_BARRA, layout_manager: new Clutter.BinLayout()});
        const pct = v ? Math.max(2, Math.min(100, v.pct)) : 0;
        barra.add_child(new St.Widget({
            style_class: `medidor-relleno ${v ? clase(v.pct) : ''}`,
            width: Math.round(ANCHO_BARRA * pct / 100),
            x_align: Clutter.ActorAlign.START,
        }));
        caja.add_child(barra);
        if (v?.resets) caja.add_child(new St.Label({text: fmtReset(v.resets), style_class: 'medidor-sub'}));
        return caja;
    }

    _bloque(titulo, d, extra) {
        const item = new PopupMenu.PopupBaseMenuItem({reactive: false, can_focus: false});
        const caja = new St.BoxLayout({orientation: Clutter.Orientation.VERTICAL, style: 'spacing: 4px;'});
        caja.add_child(new St.Label({text: `${titulo}${extra ? ' · ' + extra : ''}`, style_class: 'medidor-titulo'}));
        if (!d) {
            caja.add_child(new St.Label({text: 'Sin datos todavía', style_class: 'medidor-sub'}));
        } else {
            caja.add_child(this._fila('Ventana de 5 horas', d.five));
            caja.add_child(this._fila('Semana', d.seven));
            caja.add_child(new St.Label({text: `Último dato: ${fmtHace(d.ts)}`, style_class: 'medidor-sub'}));
        }
        item.add_child(caja);
        return item;
    }

    _pintar(datos) {
        if (!this._etiqueta) return;
        const c = datos.claude, x = datos.codex;
        this._etiqueta.set_text(`Claude ${fmtPct(c?.five)} · Codex ${fmtPct(x?.five)}`);
        this._seccion.removeAll();
        this._seccion.addMenuItem(this._bloque('Claude Code', c, null));
        this._seccion.addMenuItem(this._bloque('Codex', x, x?.plan));
    }
}
