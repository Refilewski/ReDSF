"""live.writers('car+0x54', 4.5). Windows x86/x64, Frida 17, exclusive debug registers.
Keep the object alive. Before is the last sample, which may race other threads.
"""
from contextlib import ExitStack
import struct
import time
import capstone
import frida

AGENT = """
const armed = new Map(), hits = {};
let observer, failure = '', last, active = false;
function remove(t) {
    if (!armed.has(t.id)) return;
    try {
        t.unsetHardwareWatchpoint(0);
        armed.delete(t.id);
    } catch (e) { failure = 'Cannot clear thread ' + t.id + ': ' + e; }
}
rpc.exports = {
    start(address, width, reads) {
        const p = ptr(address);
        function sample() {
            const b = p.readVolatile(width);
            if (!b || b.byteLength !== width) throw Error('Field disappeared. Select a stable object.');
            return new DataView(b)['getUint' + width * 8](0, true);
        }
        last = sample();
        Process.setExceptionHandler(e => {
            if (e.type !== 'single-step' || !armed.has(Process.getCurrentThreadId())) return false;
            if (!active || failure) return true;
            try {
                const pc = e.context.pc.toString();
                const row = hits[pc] ||= {count:0, examples:[]};
                row.count++;
                const before = last;
                last = sample();
                if (row.examples.length < 3) {
                    let ret = null;
                    try {
                        const frames = Thread.backtrace(e.context, Backtracer.ACCURATE);
                        if (frames.length) ret = frames[0].toString();
                    } catch (_) {}
                    row.examples.push([before, last, ret]);
                }
            } catch (err) { failure = String(err); }
            return true;
        });
        observer = Process.attachThreadObserver({
            onAdded(t) {
                if (failure) return;
                try {
                    armed.set(t.id, t);
                    t.setHardwareWatchpoint(0, p, width, reads ? 'rw' : 'w');
                } catch (err) {
                    armed.delete(t.id);
                    failure = 'Cannot arm thread ' + t.id + ': ' + err;
                }
            },
            onRemoved(t) { armed.delete(t.id); }
        });
        if (failure || !armed.size) throw Error(failure || 'No threads to watch');
        last = sample();
        active = true;
        return [Process.pointerSize, armed.size];
    },
    status() { return failure; },
    stop() {
        active = false;
        if (observer) observer.detach();
        for (const t of armed.values()) remove(t);
        for (const t of armed.values()) remove(t);
        if (armed.size) throw Error(failure + '. Check debug registers before continuing.');
        if (failure) throw Error(failure);
        return hits;
    }
};
"""


def watch(pid, resolve, seconds, size, reads, db, read, ready=None):
    if size not in (1, 2, 4) or not 0 < seconds <= 50:
        raise ValueError("Use size 1, 2 or 4 and a duration above zero through 50 seconds.")
    size = int(size)
    address = resolve()
    if not address or address % size:
        raise ValueError("Use a nonzero address aligned to the field width or watch one byte.")
    with ExitStack() as stack:
        session = frida.attach(pid)
        stack.callback(session.detach)
        script = session.create_script(AGENT)
        script.load()
        api = script.exports_sync
        try:
            width, threads = api.start(hex(address), size, reads)
            end = time.monotonic() + seconds
            if ready:
                ready()
            while True:
                time.sleep(max(0, min(.25, end - time.monotonic())))
                if resolve() != address:
                    raise ValueError("Place moved. Keep one object alive and retry.")
                if api.status():
                    break
                if time.monotonic() >= end:
                    break
        finally:
            try:
                hits = api.stop()
            finally:
                script.unload()
    return report(address, threads, width, hits, db, read, reads)


def told(v):
    """A word as a person would write it: most fields of the game are floats"""
    r = struct.unpack("<f", struct.pack("<I", v))[0]
    return f"{r:.6g}" if 1e-6 < abs(r) < 1e9 and v > 1 << 20 else f"{v:#x}"


def previous(md, pc, db, read):
    start = db.one("SELECT a FROM piece WHERE a < ? AND e >= ? ORDER BY a DESC LIMIT 1", pc, pc)
    if start is None or not 0 < pc - start <= 0x100000:
        return None
    for op in md.disasm(read(start, pc - start), start):
        if op.address + op.size == pc:
            return op


def report(address, threads, width, hits, db, read, reads):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32 if width == 4 else capstone.CS_MODE_64)
    md.detail = True
    mode = "reads and writes" if reads else "writes"
    lines = [f"{address:#x}, {threads} initial threads, {mode}, previous sample -> current (may race)"]
    for key, row in sorted(hits.items(), key=lambda item: -item[1]["count"]):
        pc = int(key, 16)
        op = previous(md, pc, db, read)
        name = "unresolved"
        if op is not None and any(x.type == capstone.CS_OP_MEM for x in op.operands):
            name = f"{op.address:#x} {db.where(op.address) or '?'} {op.mnemonic} {op.op_str}"
        lines.append(f"{name} (resume {pc:#x}) x{row['count']}")
        for old, new, ret in row["examples"]:
            caller = "?"
            if ret and op is not None:
                ra = int(ret, 16)
                call = previous(md, ra, db, read)
                if (call and call.mnemonic == "call" and call.operands[0].type == capstone.CS_OP_IMM
                        and call.operands[0].imm == db.at(op.address)):
                    caller = f"{ra:#x} {db.where(ra) or '?'}"
            lines.append(f"  {told(old)} -> {told(new)}, return {caller}")
    return "\n".join(lines) if hits else lines[0] + "\nNo hits."
