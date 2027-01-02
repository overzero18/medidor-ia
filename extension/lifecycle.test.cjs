const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');

function fixture() {
    const timers = new Map();
    const processes = [];
    let nextTimer = 1;
    class Process {
        constructor() { processes.push(this); this.killed = false; }
        init() {}
        communicate_utf8_async(_input, _cancel, callback) { this.callback = callback; }
        communicate_utf8_finish() { return [true, this.output ?? '{}']; }
        get_successful() { return !this.killed; }
        force_exit() { this.killed = true; }
        finish(output = '{}') { this.output = output; this.callback(this, {}); }
    }
    const GLib = {
        PRIORITY_DEFAULT: 0, SOURCE_REMOVE: false,
        get_home_dir: () => '/test-home',
        build_filenamev: parts => parts.join('/'),
        timeout_add_seconds: (_priority, seconds, callback) => {
            const id = nextTimer++;
            timers.set(id, {seconds, callback});
            return id;
        },
        source_remove: id => timers.delete(id),
    };
    const context = vm.createContext({
        GLib, Gio: {Subprocess: Process, SubprocessFlags: {STDOUT_PIPE: 1, STDERR_SILENCE: 2}},
        Extension: class {},
    });
    const source = fs.readFileSync(path.join(__dirname, 'extension.js'), 'utf8')
        .replace(/^import .*;\n/gm, '')
        .replace('export default class MedidorIA', 'class MedidorIA');
    vm.runInContext(source + '\nglobalThis.TestMedidor = MedidorIA;', context);
    const extension = new context.TestMedidor();
    extension._enabled = true;
    extension._pendingRead = null;
    extension._readTimeout = null;
    extension._boton = {destroy() {}};
    const labels = [];
    extension._claudePct = {set_text: value => labels.push(value)};
    extension._codexPct = {set_text: value => labels.push(value)};
    const rendered = [];
    extension._pintar = value => rendered.push(value);
    return {extension, timers, processes, labels, rendered};
}

test('only one reader can run at a time; successful completion releases it', () => {
    const f = fixture();
    f.extension._actualizar();
    f.extension._actualizar();
    assert.equal(f.processes.length, 1);
    assert.equal(f.timers.size, 1);
    f.processes[0].finish('{"fixture":true}');
    assert.equal(f.rendered.length, 1);
    assert.equal(f.timers.size, 0);
    f.extension._actualizar();
    assert.equal(f.processes.length, 2);
});

test('disable stops the reader and ignores its late callback', () => {
    const f = fixture();
    f.extension._actualizar();
    f.extension.disable();
    assert.equal(f.processes[0].killed, true);
    assert.equal(f.timers.size, 0);
    f.processes[0].finish();
    assert.equal(f.rendered.length, 0);
    f.extension._actualizar();
    assert.equal(f.processes.length, 1);
});

test('a late callback after reenable does not clear a newer reader', () => {
    const f = fixture();
    f.extension._actualizar();
    const old = f.processes[0];
    f.extension.disable();
    f.extension._enabled = true;
    f.extension._claudePct = {set_text() {}};
    f.extension._codexPct = {set_text() {}};
    f.extension._actualizar();
    const current = f.processes[1];
    old.finish();
    assert.equal(f.extension._pendingRead, current);
    current.finish();
    assert.equal(f.rendered.length, 1);
});

test('timeout stops a stalled reader and failure allows the next read', () => {
    const f = fixture();
    f.extension._actualizar();
    const timer = f.timers.get(f.extension._readTimeout);
    assert.equal(timer.seconds, 15);
    timer.callback();
    assert.equal(f.processes[0].killed, true);
    f.processes[0].finish();
    assert.deepEqual(f.labels, ['?', '?']);
    f.extension._actualizar();
    assert.equal(f.processes.length, 2);
});

test('invalid JSON does not leave the reader marked as busy', () => {
    const f = fixture();
    f.extension._actualizar();
    f.processes[0].finish('invalid json');
    assert.deepEqual(f.labels, ['?', '?']);
    assert.equal(f.extension._pendingRead, null);
    assert.equal(f.timers.size, 0);
});
