//! The compiled scripts in the player's own game: media/Scripts*.fchunk. They are read and kept in memory, never written.
//! Part of pull request 13 by masterpasta2009 (Lewis Vigus).
use crate::pack::{self, Pack, Res};
use std::{collections::HashMap, path::Path};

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

pub fn normalize(s:&str)->String {
    let mut parts=Vec::new();
    for part in s.replace('\\', "/").to_lowercase().split('/') {
        match part { ""|"."=>(), ".."=>{parts.pop();}, _=>parts.push(part.to_owned()) }
    }
    parts.join("/")
}

/// Read scripts directly from the owner's game archives.
pub fn read(game:&Path)->Res<HashMap<(String,String),Vec<u8>>> {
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
