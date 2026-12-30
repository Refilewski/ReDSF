"""python check_tape.py beside tape.py, with Node on PATH. No game or Frida."""
import io, subprocess, struct
import tape

fake = """
const mem=Buffer.alloc(8192), limit=1, rpc={}, hooks={};
class P {
    constructor(x){this.x=x>>>0;}
    add(x){return ptr(this.x+x);}
    sub(x){return ptr(this.x-Number(x));}
    valueOf(){return this.x;}
    toInt32(){return this.x|0;}
    toUInt32(){return this.x;}
    readU32(){return mem.readUInt32LE(this.x);}
    readPointer(){return ptr(this.readU32());}
    readByteArray(n){return mem.subarray(this.x,this.x+n);}
}
const ptr=x=>new P(x), put=(a,...xs)=>xs.forEach((v,i)=>mem.writeUInt32LE(v,a+4*i));
const Process={arch:'ia32',mainModule:{name:'Driver.exe'},findModuleByAddress:()=>({name:'dsf_bridge.dll'})};
const Interceptor={attach(a,h){hooks[+a]=h;},detachAll(){},flush(){}};
function send(k,b){if(b)process.stdout.write(Buffer.from(b));}
function setInterval(){}
"""
exercise = """
rpc.exports.begin([]);
const thread={threadId:7}, p=hooks[0x5f1ca0];
function hit(a,sp,n=0){
    hooks[a].call({threadId:7,context:{esi:ptr(100),esp:ptr(sp),eax:ptr(n)}});
}
p.onEnter.call(thread);
put(120,200); put(204,300); put(300,400,6,0x3fc00000,3,500,4,600,5,700,7);
put(416,1001); put(512,51); mem.fill(65,516,567); put(628,9); put(708,888);
put(108,340); hit(0x5f01cf,4000);
put(416,1002); put(108,308); hit(0x5f01cf,3900); hit(0x5f01dd,3896,-1);
put(108,916); put(900,1,1,123,0); hit(0x5f01dd,3996,2);
p.onLeave.call(thread);
put(108,308); hit(0x5f01cf,4000); hit(0x5f01dd,3996,0);
put(416,1003); hit(0x5f01cf,4000); hit(0x5f01dd,3996,0);
const stats=rpc.exports.end();
if(stats.lost!==0 || stats.skipped!==1) throw Error(JSON.stringify(stats));
"""
data = tape.MAGIC + subprocess.run(["node","-"],input=(fake+tape.JS+tape.HOOKS+exercise).encode(),
                                   stdout=subprocess.PIPE,check=True).stdout
rows = list(tape.calls(io.BytesIO(data)))
expected = '(1.5, "' + 'A'*48 + '"..., table@0x258[array=9], userdata@0x2bc[meta=0x378])'
if [(f,m,args,result.split(" at ")[0]) for f,m,_,args,result in rows] != [
    (1001,1,expected,"(true, nil)"), (1002,1,"()","yield"), (1003,0,"()","()")]:
    raise AssertionError(rows)
try: list(tape.calls(io.BytesIO(data[:-1])))
except struct.error: pass
else: raise AssertionError("accepted a partial event")
print("OK: 3 calls, 1 skipped, 0 lost, truncated event rejected")
