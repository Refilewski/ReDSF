//! Direct play: driving freely, and the races of race.rs. No listener or resolver is started by loading this module.
mod lan;
mod room;
pub use lan::{Beacon, Search, PORTS};
pub use room::{Endpoint, Room};
mod identity;
mod motion;
pub mod race;
pub mod blow;
pub mod skills;
pub use identity::Identity;
pub use blow::Blow;
pub use motion::{Car, History, Snapshot, LEFT, LIMIT, MOST_LEFT, PLAYERS};

// All multibyte values use little endian. Lengths are checked before slicing.
const MAX: usize = 8192;
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn byte(&mut self) -> Option<u8> { self.bytes(1)?.first().copied() }
    fn word(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?)) }
    fn number(&mut self, limit: f64) -> Option<f64> {
        let v = f32::from_bits(self.word()?) as f64;
        (v.abs() <= limit).then_some(v)
    }
    fn text(&mut self) -> Option<String> {
        let len = self.byte()? as usize;
        let s = std::str::from_utf8(self.bytes(len)?).ok()?;
        valid_name(s).then(|| s.to_owned())
    }
}
fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.trim() == s && !s.contains(['/', '\\', ':', '|'])
        && crate::guard::tame(s, 64) == s
}
