"""Lua C calls in the original. Beside record.py:
  python tape.py for 5 [--limit 100] [--out FILE]
  python tape.py show [FILE]
  python tape.py count [FILE]
Limit per native address, zero unlimited. Keep private. Refresh luamap.py for names.
Each event: id, elapsed ms, function (zero for return), L, thread, bridge,
signed count, captured count. Then value/tag pairs, strings followed by length
and up to 48 bytes padded to words, tables by array capacity, userdata by metatable.
"""
import argparse, json, sqlite3, struct, time
from collections import Counter
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent / "out/calls/lua.tape"
MAGIC = b"LuaTape1\n"
JS = """
const pending = new Map(), totals = new Map(), bridge = new Map();
const buf = new Uint32Array(65536), bytes = new Uint8Array(buf.buffer);
let pos=0, seq=0, lost=0, skipped=0, start=Date.now();
function flush() {
    if (pos) send('events', buf.buffer.slice(0,pos*4));
    pos=0;
}
function event(id,f,L,tid,n,base) {
    if (n>1000000 || (f && n<0)) throw Error('bad Lua stack');
    const k=Math.max(0,Math.min(n,128));
    if (pos+8+15*k>buf.length) flush();
    let i=pos;
    buf[i++]=id; buf[i++]=Date.now()-start; buf[i++]=f; buf[i++]=L.toUInt32();
    buf[i++]=tid; buf[i++]=bridge.get(tid)||0; buf[i++]=n; buf[i++]=k;
    for(let j=0;j<k;j++){
        const slot=base.add(j*8), v=slot.readU32(), t=slot.add(4).readU32();
        buf[i++]=v; buf[i++]=t;
        if(t===4){
            const s=ptr(v), len=s.add(12).readU32(), size=Math.min(48,len);
            buf[i++]=len;
            if(size) bytes.set(new Uint8Array(s.add(16).readByteArray(size)),4*i);
            i+=(size+3)>>>2;
        } else if(t===5 || t===7) buf[i++]=ptr(v).add(t===5?28:8).readU32();
    }
    pos=i;
}
function enter(c,tid){
    const key=c.esp.toUInt32();
    pending.delete(key);
    try {
        const L=c.esi, slot=L.add(20).readPointer().add(4).readPointer();
        const f=slot.readPointer().add(16).readU32(), base=slot.add(8);
        if(limit){
            const seen=totals.get(f)||0;
            if(seen>=limit){skipped++; return;}
            totals.set(f,seen+1);
        }
        event(++seq,f,L,tid,L.add(8).readPointer().sub(base).toInt32()>>3,base);
        pending.set(key,seq);
    } catch(e){lost++;}
}
function leave(c,tid){
    const key=c.esp.add(4).toUInt32(), id=pending.get(key);
    if(!id) return;
    pending.delete(key);
    try {
        const L=c.esi, n=c.eax.toInt32();
        event(id,0,L,tid,n,L.add(8).readPointer().sub(8*Math.max(n,0)));
    } catch(e){lost++;}
}
"""
HOOKS = """
rpc.exports = {
  begin(expected) {
    if(Process.arch!=='ia32' || Process.mainModule.name.toLowerCase()!=='driver.exe')
        throw Error('Select the 32-bit Driver.exe');
    for(const [a,b] of expected)
        if(new Uint8Array(ptr(a).readByteArray(b.length)).some((x,i)=>x!==b[i]))
            throw Error('Check Driver.exe version or other hooks at '+ptr(a));
    Interceptor.attach(ptr(0x5f1ca0),{
        onEnter(){
            const m=Process.findModuleByAddress(this.returnAddress);
            if(m && m.name.toLowerCase()==='dsf_bridge.dll'){
                this.mark=true;
                bridge.set(this.threadId,(bridge.get(this.threadId)||0)+1);
            }
        },
        onLeave(){if(this.mark) bridge.set(this.threadId,bridge.get(this.threadId)-1);}
    });
    Interceptor.attach(ptr(0x5f01dd),function(){leave(this.context,this.threadId);});
    Interceptor.attach(ptr(0x5f01cf),function(){enter(this.context,this.threadId);});
    start=Date.now();
    setInterval(flush,100);
  },
  end(){Interceptor.detachAll(); Interceptor.flush(); flush(); send('done'); return {lost,skipped};}
};
"""

def record(args):
    import record as shared
    import frida, live, threading
    done = threading.Event()
    exe = shared.gamecode.code().exe
    expected = []
    for a, size in [(0x5f01cf, 19), (0x5f1ca0, 8)]:
        i = exe.place(a)
        expected.append([a, list(exe.data[i:i+size])])
    path = args.out
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_name(path.name + ".part")
    errors = []
    with part.open("wb") as stream:
        stream.write(MAGIC)
        def receive(msg, data):
            try:
                if msg.get("payload") == "events": stream.write(data)
                elif msg.get("payload") == "done": done.set()
                else: errors.append(msg.get("description", str(msg)))
            except OSError as e: errors.append(str(e))
        session = frida.attach(live.Game().pid)
        try:
            script = session.create_script(f"const limit={args.limit};" + JS + HOOKS)
            script.on("message", receive)
            script.load()
            script.exports_sync.begin(expected)
            try: time.sleep(args.seconds)
            except KeyboardInterrupt: pass
            stats = script.exports_sync.end()
            if not done.wait(3): raise ValueError("Final batch not acknowledged, retry a shorter run")
        finally: session.detach()
    if errors: raise ValueError(errors[0])
    part.replace(path)
    print(path, stats)

def names():
    import gamecode
    db = gamecode.FOLDER / "lua.db"
    result = {}
    if db.exists():
        with sqlite3.connect(db.as_uri()+"?mode=ro", uri=True) as conn:
            for path, f in conn.execute("select path,f from value where f is not null order by length(path),path"):
                if f not in result or (path.startswith("DSF.") and not result[f].startswith("DSF.")):
                    result[f] = path
    return result

def value(stream):
    v, t = struct.unpack("<II", stream.read(8))
    if t == 0: return "nil"
    if t == 1: return "true" if v & 255 else "false"
    if t == 3: return repr(struct.unpack("<f", struct.pack("<I", v))[0])
    if t in (4,5,7):
        x, = struct.unpack("<I", stream.read(4))
        if t == 5: return f"table@{v:#x}[array={x}]"
        if t == 7: return f"userdata@{v:#x}[meta={x:#x}]"
        n = min(x,48)
        b = stream.read((n+3)&~3)
        if len(b) != (n+3)&~3: raise ValueError("Incomplete string, repeat recording")
        return json.dumps(b[:n].decode("utf8","backslashreplace")) + ("..." if x>n else "")
    return f"{ {2:'pointer',6:'function',8:'thread'}.get(t,t)}@{v:#x}"

def calls(stream):
    if stream.read(len(MAGIC)) != MAGIC: raise ValueError("Choose a LuaTape1 file")
    entries = {}
    while head := stream.read(32):
        i, ms, f, L, tid, mark, n, k = struct.unpack("<6IiI",head)
        if k != min(128,max(n,0)): raise ValueError("Invalid count, repeat recording")
        values = [value(stream) for _ in range(k)]
        if k<n: values.append(f"... +{n-k}")
        text = "yield" if n<0 else "(" + ", ".join(values) + ")"
        if f:
            entries[i] = [f,mark,f"#{i} {ms}ms T{tid} L={L:#x}",text,"missing"]
        else:
            entries[i][-1] = f"{text} at {ms}ms"
    return entries.values()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True,dest="mode")
    rec = commands.add_parser("for")
    rec.add_argument("seconds",type=float)
    rec.add_argument("--limit",type=int,default=0)
    rec.add_argument("--out",type=Path,default=DEFAULT)
    for mode in ("show","count"):
        commands.add_parser(mode).add_argument("file",type=Path,nargs="?",default=DEFAULT)
    args = parser.parse_args()
    if args.mode == "for":
        if not 0 < args.seconds < 2**32/1000 or args.limit<0: parser.error("Use positive seconds and nonnegative limit")
        return record(args)
    labels = names()
    counts = Counter()
    with args.file.open("rb") as stream:
        for f,mark,where,before,after in calls(stream):
            name = ("[DSF] " if mark else "") + labels.get(f,"?") + f"@{f:#x}"
            counts[name] += 1
            if args.mode=="show": print(where,name,before,"->",after)
    if args.mode=="count":
        for name,n in counts.most_common(): print(n,name)
        print(sum(counts.values()),"total")

if __name__=="__main__":
    try: main()
    except (OSError,ValueError,sqlite3.Error,struct.error) as e: raise SystemExit(f"Check tape file and lua.db: {e}")
