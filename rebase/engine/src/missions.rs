include!("mission_dares.rs");
use std::{collections::HashMap, ffi::{c_char,c_int,c_void,CString}, path::Path};
use crate::pack::{self, Pack, Res};

type State = c_void;
extern "C" {
    #[link_name="redsf51_luaL_newstate"]
    fn luaL_newstate() -> *mut State;
    #[link_name="redsf51_luaL_openlibs"]
    fn luaL_openlibs(l: *mut State);
    #[link_name="redsf51_lua_close"]
    fn lua_close(l: *mut State);
    #[link_name="redsf51_luaL_loadbuffer"]
    fn luaL_loadbuffer(l: *mut State, b: *const c_char, n: usize, name: *const c_char) -> c_int;
    #[link_name="redsf51_lua_pcall"]
    fn lua_pcall(l: *mut State, a: c_int, r: c_int, e: c_int) -> c_int;
    #[link_name="redsf51_lua_tolstring"]
    fn lua_tolstring(l: *mut State, i: c_int, n: *mut usize) -> *const c_char;
    #[link_name="redsf51_lua_settop"]
    fn lua_settop(l: *mut State, i: c_int);
    #[link_name="redsf51_lua_createtable"]
    fn lua_createtable(l: *mut State, a: c_int, h: c_int);
    #[link_name="redsf51_lua_pushlstring"]
    fn lua_pushlstring(l: *mut State, s: *const c_char, n: usize);
    #[link_name="redsf51_lua_setfield"]
    fn lua_setfield(l: *mut State, i: c_int, k: *const c_char);
    #[link_name="redsf51_lua_getfield"]
    fn lua_getfield(l: *mut State, i: c_int, k: *const c_char);
    #[link_name="redsf51_lua_pushnumber"]
    fn lua_pushnumber(l: *mut State, n: f32);
    #[link_name="redsf51_lua_pushboolean"]
    fn lua_pushboolean(l: *mut State, b: c_int);
    #[link_name="redsf51_lua_tonumber"]
    fn lua_tonumber(l: *mut State, i: c_int) -> f32;
    #[link_name="redsf51_lua_type"]
    fn lua_type(l: *mut State, i: c_int) -> c_int;
    #[link_name="redsf51_lua_toboolean"]
    fn lua_toboolean(l: *mut State, i: c_int) -> c_int;
}

// Convert the game's 32-bit Lua 5.1 serialization to the native size_t.
// The game uses float numbers, except for seven double-precision tutorials.
fn native_chunk(b: &[u8]) -> Res<Vec<u8>> {
    struct Reader<'a> { b: &'a [u8], pos: usize, out: Vec<u8>, width: usize }
    impl Reader<'_> {
        fn take(&mut self,n:usize)->Res<Vec<u8>> {
            let end=self.pos.checked_add(n).ok_or("Lua size overflow")?;
            let v=self.b.get(self.pos..end).ok_or("truncated Lua chunk")?.to_vec();
            self.pos=end; Ok(v)
        }
        fn copy(&mut self,n:usize)->Res<()> { let v=self.take(n)?; self.out.extend(v); Ok(()) }
        fn count(&mut self)->Res<usize> {
            let v=self.take(4)?; let n=u32::from_le_bytes(v.clone().try_into().unwrap()) as usize;
            if n>self.b.len() { return Err("invalid Lua count".into()); }
            self.out.extend(v); Ok(n)
        }
        fn string(&mut self)->Res<()> {
            let n=u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
            self.out.extend_from_slice(&n.to_le_bytes());
            self.copy(n)
        }
        fn function(&mut self,depth:usize)->Res<()> {
            if depth>100 {return Err("Lua nesting limit".into());}
            self.string()?; self.copy(12)?;
            let n=self.count()?; self.copy(n.checked_mul(4).ok_or("code size")?)?;
            let n=self.count()?;
            for _ in 0..n {
                let tag=self.take(1)?[0]; self.out.push(tag);
                match tag {
                    0=>(), 1=>self.copy(1)?, 4=>self.string()?,
                    3=>{ let v=self.take(self.width)?;
                        if self.width==8 { self.out.extend_from_slice(&(f64::from_le_bytes(v.try_into().unwrap()) as f32).to_le_bytes()); }
                        else { self.out.extend(v); }
                    },
                    _=>return Err("invalid Lua constant".into())
                }
            }
            let n=self.count()?; for _ in 0..n {self.function(depth+1)?;}
            let n=self.count()?; self.copy(n*4)?;
            let n=self.count()?; for _ in 0..n {self.string()?; self.copy(8)?;}
            let n=self.count()?; for _ in 0..n {self.string()?;}
            Ok(())
        }
    }
    if b.len()<12 || &b[..10]!=b"\x1bLua\x51\0\x01\x04\x04\x04" || ![4,8].contains(&b[10]) || b[11]!=0 {
        return Err("unsupported Lua 5.1 header".into());
    }
    let mut out=b[..12].to_vec(); out[8]=std::mem::size_of::<usize>() as u8; out[10]=4;
    let mut r=Reader{b,pos:12,out,width:b[10] as usize};
    r.function(0)?;
    Ok(r.out)
}

fn normalize(s:&str)->String {
    let mut parts=Vec::new();
    for part in s.replace('\\', "/").to_lowercase().split('/') {
        match part { ""|"."=>(), ".."=>{parts.pop();}, _=>parts.push(part.to_owned()) }
    }
    parts.join("/")
}

/// Read scripts directly from the owner's game archives.
pub fn scripts(game:&Path)->Res<HashMap<(String,String),Vec<u8>>> {
    let mut scripts=HashMap::new();
    let dir=game.join("media");
    for entry in std::fs::read_dir(&dir).map_err(|e|e.to_string())? {
        let path=entry.map_err(|e|e.to_string())?.path();
        let Some(pkg)=path.file_stem().and_then(|s|s.to_str()) else {continue};
        if !pkg.starts_with("Scripts") || path.extension().is_none_or(|x|x!="fchunk") {continue}
        let p=Pack::open(&path)?;
        let root=pack::root(&p)?;
        let rr=*root.iter().find(|e|e.is("SCRR")).ok_or("no SCRR")?;
        let h=rr.down(&p,&["SCRH"])?.read(&p)?;
        let index=rr.down(&p,&["SCRC"])?.read(&p)?;
        let code=rr.down(&p,&["SCRS"])?.read(&p)?;
        if h.len()<8 {return Err("short SCRH".into())}
        let n=pack::u32_(&h,4) as usize;
        if n.checked_mul(12)!=Some(index.len()) {return Err("bad SCRC".into())}
        for i in 0..n {
            let a=pack::u32_(&index,i*12) as usize;
            let z=if i+1<n {pack::u32_(&index,(i+1)*12) as usize} else {code.len()};
            let b=code.get(a..z).ok_or("bad script bounds")?;
            if b.len()<16 {return Err("short script".into())}
            let len=pack::u32_(b,12) as usize;
            let name=b.get(16..16+len).ok_or("bad script name")?;
            let name=String::from_utf8_lossy(name).trim_end_matches('\0').trim_start_matches('@').replace('\\', "/").to_lowercase();
            let name=name.strip_prefix("r:/resources/luascripts/").unwrap_or(&name);
            scripts.insert((pkg.to_lowercase(),normalize(name)),native_chunk(b)?);
        }
    }
    Ok(scripts)
}

#[path = "mission_native_scan.rs"]
mod mission_native_scan;
#[path = "mission_roads.rs"]
mod mission_roads;
#[path = "native_missions.rs"]
mod native;
pub use native::{NativeMissions, MissionVehicle};

pub struct Missions { lua: *mut State, pub active: Option<String> }
struct ScriptCache {
    chunks: HashMap<(String, String), Vec<u8>>,
    fields: std::sync::OnceLock<Res<String>>,
}
fn cached_scripts(game: &Path) -> Res<std::sync::Arc<ScriptCache>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<std::path::PathBuf, std::sync::Arc<ScriptCache>>>> = std::sync::OnceLock::new();
    let key = game.canonicalize().map_err(|e| e.to_string())?;
    let mut cache = CACHE.get_or_init(Default::default).lock().map_err(|e| e.to_string())?;
    if let Some(scripts) = cache.get(&key) { return Ok(scripts.clone()); }
    let scripts = std::sync::Arc::new(ScriptCache { chunks: scripts(&key)?, fields: Default::default() });
    cache.insert(key, scripts.clone());
    Ok(scripts)
}
impl Drop for Missions { fn drop(&mut self) { unsafe {lua_close(self.lua)} } }
impl Missions {
    fn error(&self)->String { unsafe {
        let mut n=0; let p=lua_tolstring(self.lua,-1,&mut n);
        let s=if p.is_null() {"Lua error".into()} else {String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8,n)).into_owned()};
        lua_settop(self.lua,0); s
    }}
    fn execute(&mut self,b:&[u8],name:&str)->Res<()> {
        let name=CString::new(name).map_err(|e|e.to_string())?;
        unsafe {
            if luaL_loadbuffer(self.lua,b.as_ptr() as _,b.len(),name.as_ptr())!=0 || lua_pcall(self.lua,0,0,0)!=0 {return Err(self.error());}
        }
        Ok(())
    }
    fn raw(game:&Path)->Res<Self> { Self::raw_with_fields(game, false) }
    fn raw_with_fields(game:&Path, discover_fields:bool)->Res<Self> {
        let scripts=cached_scripts(game)?;
        let chunks=&scripts.chunks;
        let fields=if discover_fields {
            Some(scripts.fields.get_or_init(|| mission_native_scan::discover(chunks.values())).as_ref().map_err(Clone::clone)?)
        } else { None };
        let lua=unsafe {luaL_newstate()};
        if lua.is_null() {return Err("cannot create mission Lua state".into())}
        let m=Self{lua,active:None};
        unsafe {
            luaL_openlibs(lua);
            // Scripts run without access to the operating system or filesystem.
            lua_createtable(lua,0,chunks.len() as c_int);
            for ((pkg,path),b) in chunks {
                let key=CString::new(format!("{pkg}:{path}")).map_err(|e|e.to_string())?;
                lua_pushlstring(lua,b.as_ptr() as _,b.len());
                lua_setfield(lua,-2,key.as_ptr());
            }
            lua_setfield(lua,-10002,b"missionChunks\0".as_ptr() as _);
            if let Some(fields) = fields {
                lua_pushlstring(lua,fields.as_ptr() as _,fields.len());
                lua_setfield(lua,-10002,b"missionNativeFields\0".as_ptr() as _);
            }
        }
        Ok(m)
    }
    pub fn new(game:&Path)->Res<Self> {
        let mut m=Self::raw(game)?;
        m.execute(include_bytes!("mission_host.lua"),"mission_host")?;
        Ok(m)
    }
    pub fn start(&mut self,package:&str,card:&str,logic:&str,name:&str)->Res<()> {
        let quote=|s:&str| ->String {format!("\"{}\"",s.bytes().map(|b|format!("\\{b:03}")).collect::<String>())};
        let code=format!("mission_start({},{},{},{})",quote(&package.to_lowercase()),quote(&normalize(card)),quote(&normalize(logic)),quote(name));
        self.execute(code.as_bytes(),"start mission")?;
        self.active=Some(name.into()); Ok(())
    }
    pub fn start_named(&mut self,name:&str)->Res<()> {
        let quote=name.bytes().map(|b|format!("\\{b:03}")).collect::<String>();
        self.execute(format!("mission_start_named(\"{quote}\")").as_bytes(),"start named mission")?;
        self.active=Some(name.into());
        Ok(())
    }
    pub fn input(&mut self,accelerate:bool,brake:bool)->Res<()> {
        unsafe {
            lua_getfield(self.lua,-10002,b"mission_input\0".as_ptr() as _);
            lua_pushboolean(self.lua,accelerate as c_int);
            lua_pushboolean(self.lua,brake as c_int);
            if lua_pcall(self.lua,2,0,0)!=0 {return Err(self.error())}
        }
        Ok(())
    }
    /// Advance to the next story card when the current story mission completes.
    pub fn next_story(&mut self, name:&str)->Res<Option<String>> {
        let quote=name.bytes().map(|b|format!("\\{b:03}")).collect::<String>();
        unsafe {
            let code=format!("return mission_next(\"{quote}\")");
            if luaL_loadbuffer(self.lua,code.as_ptr() as _,code.len(),b"next mission\0".as_ptr() as _)!=0
                || lua_pcall(self.lua,0,1,0)!=0 {return Err(self.error())}
            let mut len=0;
            let p=lua_tolstring(self.lua,-1,&mut len);
            let result=if p.is_null() {None} else {
                Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8,len)).into_owned())
            };
            lua_settop(self.lua,0);
            Ok(result)
        }
    }
    pub fn spawn(&mut self)->Res<Option<([f64;3],f64)>> {
        unsafe {
            lua_getfield(self.lua,-10002,b"mission_spawn\0".as_ptr() as _);
            if lua_pcall(self.lua,0,4,0)!=0 {return Err(self.error())}
            let value=if lua_type(self.lua,-4)==3 {
                Some(([lua_tonumber(self.lua,-4) as f64,lua_tonumber(self.lua,-3) as f64,
                    lua_tonumber(self.lua,-2) as f64],lua_tonumber(self.lua,-1) as f64))
            } else {None};
            lua_settop(self.lua,0);
            Ok(value)
        }
    }
    /// Target requested by a mission's scripted driving behaviour.
    pub fn drive_target(&mut self)->Res<Option<[f64;3]>> {
        unsafe {
            lua_getfield(self.lua,-10002,b"mission_drive_target\0".as_ptr() as _);
            if lua_pcall(self.lua,0,3,0)!=0 {return Err(self.error())}
            let target=if lua_type(self.lua,-3)==3 {
                Some([lua_tonumber(self.lua,-3) as f64,lua_tonumber(self.lua,-2) as f64,lua_tonumber(self.lua,-1) as f64])
            } else {None};
            lua_settop(self.lua,0);
            Ok(target)
        }
    }
    pub fn step(&mut self,dt:f64,pos:[f64;3],speed:f64,damage:f64)->Res<bool> {
        unsafe {
            lua_getfield(self.lua,-10002,b"mission_step\0".as_ptr() as _);
            for n in [dt,pos[0],pos[1],pos[2],speed,damage] {lua_pushnumber(self.lua,n as f32);}
            if lua_pcall(self.lua,6,1,0)!=0 {return Err(self.error())}
            let done=lua_toboolean(self.lua,-1)!=0;
            lua_settop(self.lua,0);
            if done {self.active=None;}
            Ok(done)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn game_mission_logic() {
        let Some(game)=std::env::var_os("DSF_GAME_DIR") else {return};
        let mut m=Missions::new(Path::new(&game)).unwrap();
        m.start("ScriptsExposition","exposition_01_forty_adam_thirty.lua",
            "logic/01_forty_adam_thirty_logic.lua","Exposition 01 Forty Adam Thirty").unwrap();
        m.start_named("Exposition 01 Forty Adam Thirty").unwrap();
        assert_eq!(m.next_story("Exposition 01 Forty Adam Thirty").unwrap().as_deref(), Some("Exposition pre crash chase"));
        assert!(m.spawn().unwrap().is_some());
        m.input(true,false).unwrap();
        assert!(m.drive_target().unwrap().is_none());
        for _ in 0..1200 {m.step(1./120.,[0.;3],0.,0.).unwrap();}
        assert!(m.active.is_some());
    }
}
