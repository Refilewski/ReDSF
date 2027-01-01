//! Which functions the scripts expect from the engine: every global that no script sets, with its fields. Read from the bytecode, the same way as rebase/missions/natives.py.
//! Part of pull request 13 by masterpasta2009 (Lewis Vigus).
use std::collections::{HashMap, HashSet};

type Names = HashSet<String>;
type Result<T> = std::result::Result<T, String>;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    size: usize,
    number: usize,
}
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let end = self.pos.checked_add(n).ok_or("Lua scan size overflow")?;
        let bytes = self.bytes.get(self.pos..end).ok_or("truncated Lua scan")?;
        self.pos = end;
        Ok(bytes)
    }
    fn count(&mut self) -> Result<usize> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
        if n > self.bytes.len() { return Err("invalid Lua scan count".into()); }
        Ok(n)
    }
    fn string(&mut self) -> Result<Option<String>> {
        let size = self.size;
        let n = match size {
            4 => u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize,
            8 => usize::try_from(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
                .map_err(|_| "invalid Lua string size")?,
            _ => return Err("invalid Lua string width".into()),
        };
        if n == 0 { return Ok(None); }
        let bytes = self.take(n)?;
        Ok(Some(bytes[..n-1].iter().map(|&b| char::from(b)).collect()))
    }
    fn function(&mut self, depth: usize, scan: &mut Scan) -> Result<()> {
        if depth > 100 { return Err("Lua scan nesting limit".into()); }
        self.string()?;
        self.take(12)?;
        let n = self.count()?;
        let code = self.take(n.checked_mul(4).ok_or("Lua code size")?)?.to_vec();
        let n = self.count()?;
        let mut constants = Vec::with_capacity(n);
        for _ in 0..n {
            let tag = self.take(1)?[0];
            constants.push(match tag {
                0 => None,
                1 => { self.take(1)?; None },
                3 => { self.take(self.number)?; None },
                4 => self.string()?,
                _ => return Err("invalid Lua scan constant".into()),
            });
        }
        scan.instructions(&code, &constants);
        let n = self.count()?;
        for _ in 0..n { self.function(depth+1, scan)?; }
        let n = self.count()?;
        self.take(n.checked_mul(4).ok_or("Lua line size")?)?;
        let n = self.count()?;
        for _ in 0..n { self.string()?; self.take(8)?; }
        let n = self.count()?;
        for _ in 0..n { self.string()?; }
        Ok(())
    }
}

#[derive(Clone)]
enum Register { Global(String), Constant(String) }
#[derive(Default)]
struct Scan {
    reads: Names,
    sets: Names,
    forced: Names,
    modules: Names,
}
impl Scan {
    fn instructions(&mut self, code: &[u8], constants: &[Option<String>]) {
        let mut registers: HashMap<usize, Register> = HashMap::new();
        for bytes in code.chunks_exact(4) {
            let word = u32::from_le_bytes(bytes.try_into().unwrap()) as usize;
            let op = word & 63;
            let a = (word >> 6) & 255;
            let c = (word >> 14) & 511;
            let b = word >> 23;
            let bx = word >> 14;
            match op {
                5 => {
                    if let Some(Some(name)) = constants.get(bx) {
                        self.reads.insert(name.clone());
                        registers.insert(a, Register::Global(name.clone()));
                    } else { registers.remove(&a); }
                }
                1 => {
                    if let Some(Some(name)) = constants.get(bx) {
                        registers.insert(a, Register::Constant(name.clone()));
                    } else { registers.remove(&a); }
                }
                0 => {
                    if let Some(value) = registers.get(&b).cloned() {
                        registers.insert(a, value);
                    } else { registers.remove(&a); }
                }
                7 => { if let Some(Some(name)) = constants.get(bx) { self.sets.insert(name.clone()); } }
                6 | 11 => {
                    let source = registers.get(&b).cloned();
                    registers.remove(&a);
                    let key = if c >= 256 {
                        constants.get(c-256).and_then(|v|v.as_ref()).cloned()
                    } else if let Some(Register::Constant(k)) = registers.get(&c) {
                        Some(k.clone())
                    } else { None };
                    if let (Some(Register::Global(src)), Some(key)) = (source, key) {
                        self.reads.insert(format!("{src}.{key}"));
                        if src == "_G" {
                            self.reads.insert(key.clone());
                            registers.insert(a, Register::Global(key));
                        }
                    }
                }
                28 => {
                    if matches!(registers.get(&a), Some(Register::Global(s)) if s == "module") {
                        if let Some(Register::Constant(name)) = registers.get(&(a+1)) {
                            self.modules.insert(name.clone());
                        }
                    }
                    registers.retain(|r, _| *r < a);
                }
                22..=27 | 31..=33 => registers.clear(),
                _ => { registers.remove(&a); }
            }
            // Match the global writes detected by the original scanner.
            if op == 9 && matches!(registers.get(&a), Some(Register::Global(s)) if s == "_G") {
                if b >= 256 {
                    if let Some(Some(key)) = constants.get(b-256) { self.forced.insert(key.clone()); }
                } else if let Some(Register::Constant(key)) = registers.get(&b) {
                    self.forced.insert(key.clone());
                }
            }
        }
    }
}

/// Discover engine globals and their fields from the installed Lua chunks.
/// Implements the same register tracking and module scoping as natives.py.
pub fn discover<'a>(chunks: impl Iterator<Item=&'a Vec<u8>>) -> Result<String> {
    let mut globals = Names::new();
    let mut own: HashMap<String, Names> = HashMap::new();
    let mut files = Vec::new();
    for bytes in chunks {
        if bytes.len() < 12 || &bytes[..4] != b"\x1bLua" {
            return Err("invalid Lua scan header".into());
        }
        let mut reader = Reader { bytes, pos: 12, size: bytes[8] as usize, number: bytes[10] as usize };
        let mut scan = Scan::default();
        reader.function(0, &mut scan)?;
        globals.extend(scan.forced);
        for module in &scan.modules {
            globals.insert(module.split('.').next().unwrap_or("").to_owned());
            own.entry(module.clone()).or_default().extend(scan.sets.iter().cloned());
        }
        if scan.modules.is_empty() { globals.extend(scan.sets); }
        files.push((scan.reads, scan.modules));
    }
    let lua: Names = "assert collectgarbage dofile error _G getfenv getmetatable ipairs load loadfile loadstring module next pairs pcall print rawequal rawget rawset require select setfenv setmetatable tonumber tostring type unpack xpcall _VERSION coroutine debug io math os package string table newproxy gcinfo arg".split_whitespace().map(str::to_owned).collect();
    let mut reads = Names::new();
    for (names, modules) in files {
        let local: Names = modules.iter().filter_map(|m|own.get(m))
            .flat_map(|s|s.iter().cloned()).collect();
        for name in names {
            if !local.contains(name.split('.').next().unwrap_or("")) { reads.insert(name); }
        }
    }
    let native: Names = reads.iter().filter(|n| !n.contains('.') && !globals.contains(*n) && !lua.contains(*n))
        .cloned().collect();
    let mut fields: Vec<_> = reads.into_iter()
        .filter(|n| native.contains(n.split('.').next().unwrap_or(""))).collect();
    fields.sort_by(|a,b| {
        let root_a = a.split('.').next().unwrap_or("").to_lowercase();
        let root_b = b.split('.').next().unwrap_or("").to_lowercase();
        root_a.cmp(&root_b).then(a.cmp(b))
    });
    Ok(fields.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::discover;

    fn chunk(words: &[u32], constants: &[&str]) -> Vec<u8> {
        let mut b = b"\x1bLua\x51\0\x01\x04\x08\x04\x04\0".to_vec();
        b.extend_from_slice(&0u64.to_le_bytes()); // source
        b.extend_from_slice(&[0; 12]); // line numbers and function flags
        b.extend_from_slice(&(words.len() as u32).to_le_bytes());
        for w in words { b.extend_from_slice(&w.to_le_bytes()); }
        b.extend_from_slice(&(constants.len() as u32).to_le_bytes());
        for s in constants {
            b.push(4);
            b.extend_from_slice(&((s.len()+1) as u64).to_le_bytes());
            b.extend_from_slice(s.as_bytes());
            b.push(0);
        }
        b.extend_from_slice(&[0; 16]); // child functions and debug tables
        b
    }

    #[test]
    fn discovers_native_fields_and_excludes_script_globals() {
        let global = |a: u32, bx: u32| 5 | (a << 6) | (bx << 14);
        let set = |a: u32, bx: u32| 7 | (a << 6) | (bx << 14);
        let field = 6 | (1 << 6) | (257 << 14);
        let definition = chunk(&[set(0, 0)], &["ScriptGlobal"]);
        let usage = chunk(&[global(0, 0), field, global(0, 2)],
            &["NativeAPI", "run", "ScriptGlobal"]);
        assert_eq!(discover([&definition, &usage].into_iter()).unwrap(), "NativeAPI\nNativeAPI.run");
    }
}
