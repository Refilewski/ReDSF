//! Hash the files actually present in each enabled mod. No paths outside
//! the mod, file bytes, author data or local installation paths go on the wire.
use super::{valid_name, Reader, MAX};
use crate::{guard, mods, origin::sha256};
use std::{fs, io::{self, Read}, path::Path};

const MODS: usize = 48;
/// The last byte is the version of the messages, higher with every change of them
const MAGIC: &[u8] = b"RDSF\x02";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    version: String,
    // Preserve load order. Later overrides can change the result.
    list: Vec<(String, String)>,
}

fn files(dir: &Path, root: &Path, depth: usize, out: &mut Vec<(String, String)>) -> io::Result<()> {
    if depth > guard::DEEP { return Err(io::ErrorKind::InvalidData.into()); }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let m = fs::symlink_metadata(&path)?;
        if m.file_type().is_symlink() { return Err(io::ErrorKind::InvalidData.into()); }
        if m.is_dir() { files(&path, root, depth + 1, out)?; continue; }
        if !m.is_file() || m.len() > guard::ONE || out.len() >= guard::FILES { return Err(io::ErrorKind::InvalidData.into()); }
        let name = path.strip_prefix(root).ok().and_then(Path::to_str).ok_or(io::ErrorKind::InvalidData)?;
        let name = name.replace(std::path::MAIN_SEPARATOR, "/");
        if name.len() > 1024 || name.contains('\\') { return Err(io::ErrorKind::InvalidData.into()); }
        // Fixed-size leaves bound memory even for large texture packs. A
        // short filesystem read must not change chunk boundaries.
        let mut f = fs::File::open(&path)?;
        let mut left = m.len();
        let mut chunks = left.to_le_bytes().to_vec();
        let mut buf = vec![0; left.min(1024 * 1024) as usize];
        while left > 0 {
            let n = left.min(buf.len() as u64) as usize;
            f.read_exact(&mut buf[..n])?;
            chunks.extend_from_slice(sha256(&buf[..n]).as_bytes());
            left -= n as u64;
        }
        if f.read(&mut [0])? != 0 { return Err(io::ErrorKind::InvalidData.into()); }
        out.push((name, sha256(&chunks)));
    }
    Ok(())
}

fn digest(dir: &Path) -> Result<String, String> {
    if !guard::look(dir).is_empty() { return Err("mod failed the safety check".into()); }
    let mut list = Vec::new();
    files(dir, dir, 0, &mut list).map_err(|_| "cannot read mod contents")?;
    list.sort_unstable();
    let mut all = Vec::new();
    for (name, sum) in list {
        all.extend_from_slice(&(name.len() as u32).to_le_bytes());
        all.extend_from_slice(name.as_bytes());
        all.extend_from_slice(sum.as_bytes());
    }
    Ok(sha256(&all))
}

impl Identity {
    pub fn active() -> Result<Self, String> { Self::from_mods(mods::on()) }
    pub fn from_mods(enabled: &[mods::Mod]) -> Result<Self, String> {
        let mut id = Self { version: env!("CARGO_PKG_VERSION").into(), list: vec![] };
        if enabled.len() > MODS { return Err("too many active mods for online play".into()); }
        for m in enabled {
            if !valid_name(&m.key) || id.list.iter().any(|(name, _)| *name == m.key) { return Err("invalid or duplicate mod name".into()); }
            id.list.push((m.key.clone(), digest(&m.dir).map_err(|why| format!("{}: {why}", m.key))?));
        }
        Ok(id)
    }

    pub fn differences(&self, host: &Self) -> Vec<String> {
        let mut diff = vec![];
        if self.version != host.version { diff.push(format!("version {} / {}", self.version, host.version)); }
        for (k, h) in &host.list {
            match self.list.iter().find(|(name, _)| name == k) {
                None => diff.push(format!("missing {k}")),
                Some((_, sum)) if sum != h => diff.push(format!("different {k}")),
                _ => {}
            }
        }
        for (k, _) in &self.list {
            if !host.list.iter().any(|(name, _)| name == k) { diff.push(format!("extra {k}")); }
        }
        if diff.is_empty() && self.list != host.list {
            for ((a, _), (b, _)) in self.list.iter().zip(&host.list) {
                if a != b { diff.push(format!("load order {a} / {b}")); }
            }
        }
        diff
    }

    pub fn hello(&self, slot: u8) -> Vec<u8> {
        let mut b = MAGIC.to_vec();
        b.extend([slot, self.version.len() as u8]);
        b.extend(self.version.as_bytes());
        b.push(self.list.len() as u8);
        for (key, sum) in &self.list {
            b.push(key.len() as u8);
            b.extend(key.as_bytes());
            b.extend(sum.as_bytes());
        }
        b
    }
    pub fn parse(b: &[u8]) -> Option<(u8, Self)> {
        let mut r = Reader(b);
        if b.len() > MAX || r.bytes(MAGIC.len())? != MAGIC { return None; }
        let slot = r.byte()?;
        let version = r.text()?;
        let count = r.byte()? as usize;
        if slot as usize >= super::PLAYERS || count > MODS { return None; }
        let mut list = vec![];
        for _ in 0..count {
            let key = r.text()?;
            if list.iter().any(|(k, _)| *k == key) { return None; }
            let sum = r.bytes(64)?;
            if !sum.iter().all(u8::is_ascii_hexdigit) { return None; }
            list.push((key, std::str::from_utf8(sum).ok()?.to_owned()));
        }
        r.0.is_empty().then_some((slot, Self { version, list }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_list_or_a_named_reason() {
        let mut host = Identity::from_mods(&[]).unwrap();
        host.list = vec![("roads".into(), "a".repeat(64)), ("sky".into(), "b".repeat(64))];
        let msg = host.hello(2);
        for n in 0..msg.len() { assert!(Identity::parse(&msg[..n]).is_none()); }
        assert_eq!(Identity::parse(&msg), Some((2, host.clone())));
        let mut changed = host.clone();
        changed.list.reverse();
        assert_eq!(changed.differences(&host).len(), 2);
        changed.list[0].0 = "night".into();
        changed.list[1].1 = "c".repeat(64);
        changed.version = "older".into();
        let d = changed.differences(&host);
        assert!(d[0].contains("older"));
        assert_eq!(&d[1..], ["different roads", "missing sky", "extra night"]);
        for k in ["", "a/b", "..\\etc", "a\n", "a|b"] { assert!(!valid_name(k)); }
        let mut msg = msg;
        msg.push(0);
        assert!(Identity::parse(&msg).is_none());
    }
}
