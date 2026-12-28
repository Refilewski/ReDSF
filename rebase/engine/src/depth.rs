//! Keyboards that say how deep a key is pressed (Hall effect and the like): then W is a throttle and A half a turn of the wheel. Read through the HID part of SDL3, without the maker's program, except for Razer, whose keyboards only speak while Synapse runs.
//! None of the makers but Wooting describes this. How the reports look: calamity-inc/Soup, AnalogueKeyboard.cpp (MIT, 2021-2026 Calamity, Inc.), read on 2026-12-28; the code is our own. No such keyboard was here: tested with reports made by hand.
//! Left out: Keychron and Lemokey (whole reports only with somebody else's firmware) and Madlions; both have to be asked key by key.
use crate::pad::Sdl; use std::{collections::HashMap, ffi::{c_char, c_int, c_void, CStr}, time::{Duration, Instant}};
type P = *mut c_void;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Make { Wooting, Wooting2, Razer(u8), DrunkDeer, NuPhy(u16) }
const MAKERS: [u16; 5] = [0x31E3, 0x03EB, 0x1532, 0x352D, 0x19F5];
fn make(vendor: u16, product: u16, page: u16, usage: u16) -> Option<Make> {
    match (vendor, product, page) { (0x31E3, _, 0xFF53) => Some(Make::Wooting2), (0x31E3, _, 0xFF54) | (0x03EB, 0xFF01 | 0xFF02, 0xFF54) => Some(Make::Wooting), (0x1532, 0x0266 | 0x0282, _) => Some(Make::Razer(7)), (0x1532, 0x02A6 | 0x02A7 | 0x02B0, _) => Some(Make::Razer(11)),
        (0x352D, 0x2382 | 0x2383 | 0x2384 | 0x2386 | 0x2391, _) => Some(Make::DrunkDeer), (0x19F5, _, 1) if usage == 0 => Some(Make::NuPhy(product)), _ => None }
}

/// From the numbers of USB (page 7), from 4 on, to our scan codes
const USB: [u16; 97] = [0x1E, 0x30, 0x2E, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1F, 0x14, 0x16, 0x2F, 0x11, 0x2D, 0x15, 0x2C, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x1C, 0x01, 0x0E, 0x0F, 0x39, 0x0C, 0x0D, 0x1A, 0x1B, 0x2B, 0x2B, 0x27, 0x28, 0x29, 0x33, 0x34, 0x35, 0x3A,
    0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x41, 0x42, 0x43, 0x44, 0x57, 0x58, 0x137, 0x46, 0x45, 0x152, 0x147, 0x149, 0x153, 0x14F, 0x151, 0x14D, 0x14B, 0x150, 0x148, 0x145, 0x135, 0x37, 0x4A, 0x4E, 0x11C, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49, 0x52, 0x53, 0x56];
const MODIFIERS: [u16; 8] = [0x1D, 0x2A, 0x38, 0x15B, 0x11D, 0x36, 0x138, 0x15C];
fn usb(n: u16) -> Option<u16> { if n >= 0xE0 { MODIFIERS.get(n as usize - 0xE0).copied() } else { USB.get((n as usize).checked_sub(4)?).copied() } }
/// Rows of Razer's own numbers: the first one, then the scan codes one after another
const RAZER: [(u8, &[u16]); 11] = [(0x01, &[0x29, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D]), (0x0F, &[0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B]), (0x1E, &[0x3A, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2B, 0x1C, 0x2A, 0x56, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35]), (0x39, &[0x36, 0x1D]), (0x3C, &[0x38, 0x39, 0x138]), (0x40, &[0x11D]),
    (0x4B, &[0x152, 0x153]), (0x4F, &[0x14B, 0x147, 0x14F]), (0x53, &[0x148, 0x150, 0x149, 0x151]), (0x59, &[0x14D]), (0x6E, &[0x01])];
fn razer(n: u8) -> Option<u16> { RAZER.iter().find_map(|(from, l)| l.get(n.checked_sub(*from)? as usize).copied()) }
/// DrunkDeer: rows of 21 places; the row, the first place, then the scan codes
const DEER: [(usize, usize, &[u16]); 12] = [(0, 0, &[0x01]), (0, 2, &[0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x41, 0x42, 0x43, 0x44, 0x57, 0x58, 0x153]), (1, 0, &[0x29, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E]), (2, 0, &[0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x2B]), (3, 0, &[0x3A, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28]), (3, 13, &[0x1C]),
    (4, 0, &[0x2A]), (4, 2, &[0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35]), (4, 13, &[0x36, 0x148]), (5, 0, &[0x1D, 0x15B, 0x38]), (5, 6, &[0x39]), (5, 14, &[0x14B, 0x150, 0x14D])];

/// What a report says: all keys that are pressed (the others are let go), only one key, or a part of a longer answer
#[derive(PartialEq, Debug)] enum Said { All(Vec<(u16, f64)>), One(u16, f64), Part, Nothing }
/// Reads one report. so_far: parts of DrunkDeer's answer, which comes in three
fn read(make: Make, r: &[u8], so_far: &mut Vec<u8>) -> Said {
    let some = |l: Vec<(Option<u16>, f64)>| Said::All(l.into_iter().filter_map(|(k, v)| k.filter(|_| v > 0.).map(|k| (k, v.min(1.)))).collect());
    match make {
        Make::Wooting => some(r.chunks_exact(3).map(|c| (u16::from_be_bytes([c[0], c[1]]), c[2])).take_while(|c| c.0 != 0).map(|(k, v)| (usb(k), v as f64 / 255.)).collect()),
        Make::Wooting2 => some(r.chunks_exact(4).take_while(|c| c[1] != 0).map(|c| (usb(((c[2] >> 2 & 15) as u16) << 8 | c[1] as u16), ((c[3] as u16) << 2 | (c[2] >> 6) as u16) as f64 / 1023.)).collect()),
        Make::Razer(id) => if r.first() != Some(&id) { Said::Nothing } else { some(r[1..].chunks_exact(if id == 7 { 2 } else { 3 }).take_while(|c| c[0] != 0).map(|c| (razer(c[0]), c[1] as f64 / 255.)).collect()) },
        Make::NuPhy(product) => { if r.len() < 8 || r[0] != 0xA0 { return Said::Nothing; } let n = |i: usize| u16::from_be_bytes([r[i], r[i + 1]]); let code = if r[2] == 0 { usb(r[3] as u16) } else if r[3] == 0 && r[2].is_power_of_two() { Some(MODIFIERS[r[2].trailing_zeros() as usize]) } else { None };
            let much = match product { 0x6132 if r.len() >= 16 && n(14) > 0 => n(6) as f64 / n(14) as f64, 0x6120 | 0xFEE0 => n(4) as f64 / 1600., _ => n(4) as f64 / 800. }; code.map_or(Said::Nothing, |k| Said::One(k, much.min(1.))) }
        Make::DrunkDeer => { if r.len() < 64 || r[0] != 4 { return Said::Nothing; } so_far.extend(&r[5..64]); if so_far.len() < 3 * 59 { return Said::Part; } let all = std::mem::take(so_far); some(DEER.iter().flat_map(|(row, at, l)| l.iter().enumerate().map(move |(i, k)| (row * 21 + at + i, *k))).map(|(i, k)| (Some(k), all[i] as f64 / 40.)).collect()) }
    }
}

/// SDL lists only pads unless it is told otherwise. Only while we look, so that its own search for pads stays quick
unsafe fn everything(s: &Sdl, yes: bool) { (s.SetHint)(c"SDL_HIDAPI_ENUMERATE_ONLY_CONTROLLERS".as_ptr(), if yes { c"0" } else { c"1" }.as_ptr()); }
struct One { path: Vec<u8>, dev: P, make: Make, name: String, parts: Vec<u8>, asked: Option<Instant>, spoke: bool }
/// SDL_hid_device_info
#[repr(C)] struct Info { path: *const c_char, vendor: u16, product: u16, serial: *const u16, release: u16, maker: *const u16, name: *const u16, page: u16, usage: u16, interface: c_int, class: [c_int; 3], bus: c_int, next: *mut Info }
/// A key that was let go stays here at 0 for a moment, until Windows says so too; else it would count as fully pressed for one picture
#[derive(Default)] pub struct Depths { open: Vec<One>, change: Option<u32>, now: HashMap<u16, (f64, Instant)> }
const REST: Duration = Duration::from_millis(250);
impl Depths {
    /// The keyboard that has said something, else the first one found
    pub fn name(&self) -> Option<&str> { self.open.iter().find(|o| o.spoke).or(self.open.first()).map(|o| o.name.as_str()) }
    /// By scan code, 0-1. The first and the last bit of the way count as nothing and as all
    pub fn keys(&self) -> HashMap<u16, f64> { self.now.iter().map(|(k, v)| (*k, ((v.0 - 0.08) / 0.84).clamp(0., 1.))).collect() }
    fn take(&mut self, s: Said, now: Instant) { match s { Said::All(l) => { for (k, v) in &mut self.now { if v.0 > 0. && !l.iter().any(|q| q.0 == *k) { *v = (0., now); } } for (k, v) in l { self.now.insert(k, (v, now)); } } Said::One(k, v) => { self.now.insert(k, (v, now)); } Said::Part | Said::Nothing => {} } }
    pub(crate) fn step(&mut self, s: &Sdl) { unsafe {
        let n = (s.hid_device_change_count)(); if self.change != Some(n) { self.change = Some(n); self.look(s); } // looking takes a while, so only when something was plugged in
        let now = Instant::now(); let mut gone = vec![]; for i in 0..self.open.len() {
            let (mut b, mut said) = ([0u8; 256], vec![]); let o = &mut self.open[i]; for _ in 0..64 { let n = (s.hid_read)(o.dev, b.as_mut_ptr(), b.len()); if n < 0 { gone.push(i); } if n <= 0 { break; } let r = read(o.make, &b[..n as usize], &mut o.parts); if r != Said::Nothing { o.spoke = true; } if !matches!(r, Said::Nothing | Said::Part) { o.asked = None; said.push(r); } }
            if o.make == Make::DrunkDeer && o.asked.is_none_or(|t| t.elapsed() > Duration::from_millis(60)) { o.parts.clear(); o.asked = Some(now); let mut ask = [0u8; 64]; ask[..4].copy_from_slice(&[4, 0xB6, 3, 1]); if (s.hid_write)(o.dev, ask.as_ptr(), 64) < 0 && !gone.contains(&i) { gone.push(i); } } // it only answers
            for r in said { self.take(r, now); }
        }
        for i in gone.into_iter().rev() { let o = self.open.remove(i); (s.hid_close)(o.dev); if o.spoke { crate::log::note(&format!("keyboard gone: {}", o.name)); self.now.clear(); } }
        self.now.retain(|_, v| v.0 > 0. || v.1.elapsed() < REST);
    } }
    unsafe fn look(&mut self, s: &Sdl) { everything(s, true); for v in MAKERS { let list = (s.hid_enumerate)(v, 0); let mut at = list.cast::<Info>(); while let Some(i) = at.as_ref() { at = i.next; let Some(make) = make(i.vendor, i.product, i.page, i.usage) else { continue }; if i.path.is_null() { continue; } let path = CStr::from_ptr(i.path).to_bytes().to_vec(); if self.open.iter().any(|o| o.path == path) { continue; }
        let dev = (s.hid_open_path)(i.path); if dev.is_null() { continue; } (s.hid_set_nonblocking)(dev, 1); let name = if i.name.is_null() { "Keyboard".into() } else { let n = (0..200).take_while(|k| *i.name.add(*k) != 0).count(); String::from_utf16_lossy(std::slice::from_raw_parts(i.name, n)) };
        crate::log::note(&format!("keyboard with depth: {name}, {make:?}, page {:x}", i.page)); self.open.push(One { path, dev, make, name, parts: vec![], asked: None, spoke: false }); } if !list.is_null() { (s.hid_free_enumeration)(list); } } everything(s, false); }
    pub(crate) fn close(&mut self, s: &Sdl) { for o in self.open.drain(..) { unsafe { (s.hid_close)(o.dev); } } }
}

#[cfg(test)] mod tests {
    use super::*;
    fn all(m: Make, r: &[u8]) -> Vec<(u16, i32)> { match read(m, r, &mut vec![]) { Said::All(l) => l.into_iter().map(|(k, v)| (k, (v * 100.).round() as i32)).collect(), s => panic!("{s:?}") } }
    #[test] fn every_make() {
        assert_eq!(all(Make::Wooting, &[0, 0x1A, 255, 0, 0x04, 51, 0, 0x52, 0, 4, 9, 200, 0, 0, 0, 0, 7, 9]), [(0x11, 100), (0x1E, 20)]); // W, A, up at 0, Fn, end
        assert_eq!(all(Make::Wooting2, &[0x42, 0x16, 0xC1, 0x7F, 0, 0xE1, 0, 0x80, 0, 0, 0, 0, 1, 4, 0, 9]), [(0x1F, 50), (0x2A, 50)]); assert_eq!(all(Make::Wooting, &[0; 48]), []);
        assert_eq!(all(Make::Razer(7), &[7, 0x12, 255, 0x1F, 51, 0, 0]), [(0x11, 100), (0x1E, 20)]); assert_eq!(all(Make::Razer(11), &[11, 0x20, 51, 9, 0x54, 102, 9, 0, 0, 0]), [(0x1F, 20), (0x150, 40)]); assert_eq!(read(Make::Razer(11), &[7, 0x12, 255], &mut vec![]), Said::Nothing);
        assert_eq!(read(Make::NuPhy(1), &[0xA0, 0x10, 0, 0x1A, 1, 0x90, 0, 0], &mut vec![]), Said::One(0x11, 0.5)); assert_eq!(read(Make::NuPhy(1), &[0xA0, 0x10, 2, 0, 3, 0x20, 0, 0], &mut vec![]), Said::One(0x2A, 1.)); assert_eq!(read(Make::NuPhy(1), &[1, 0, 0, 0x1A, 1, 1, 1, 1], &mut vec![]), Said::Nothing);
        let mut deer = vec![0u8; 3 * 59]; deer[2 * 21 + 2] = 20; deer[3 * 21 + 1] = 60; deer[5 * 21 + 16] = 40; let mut parts = vec![]; let mut last = Said::Nothing; for (i, c) in deer.chunks(59).enumerate() { last = read(Make::DrunkDeer, &[&[4, 0, 0, i as u8, 0][..], c].concat(), &mut parts); assert_eq!(last == Said::Part, i < 2); } let Said::All(l) = last else { panic!() }; assert_eq!(l, [(0x11, 0.5), (0x1E, 1.), (0x14D, 1.)]);
    }
    #[test] fn letting_go() {
        let mut d = Depths::default(); let t = Instant::now(); d.take(Said::All(vec![(0x11, 0.5), (0x1E, 1.)]), t); assert!((d.keys()[&0x11] - 0.5).abs() < 1e-9); d.take(Said::All(vec![(0x1E, 0.05)]), t); assert_eq!((d.keys()[&0x11], d.keys()[&0x1E]), (0., 0.)); d.take(Said::One(0x20, 1.), t); assert_eq!(d.keys().len(), 3);
    }
    #[test] fn the_tables_have_no_key_twice() { for l in [USB.iter().chain(&MODIFIERS).copied().filter(|k| *k != 0x2B).collect::<Vec<_>>(), RAZER.iter().flat_map(|r| r.1).copied().collect(), DEER.iter().flat_map(|r| r.2).copied().collect()] { let mut s = l.clone(); s.sort(); s.dedup(); assert_eq!(s.len(), l.len()); } assert_eq!([usb(0x04), usb(0x1D), usb(0x1E), usb(0x27), usb(0x3A), usb(0x45), usb(0x52), usb(0x64), usb(0xE6), usb(3), usb(0x65)], [Some(0x1E), Some(0x2C), Some(2), Some(0x0B), Some(0x3B), Some(0x58), Some(0x148), Some(0x56), Some(0x138), None, None]); }
    /// Every device of this computer through the real SDL: is `Info` what SDL gives
    #[test] fn sdl_lists_devices() { assert_eq!((std::mem::offset_of!(Info, page), std::mem::offset_of!(Info, next)), (48, 72)); let _one = crate::pad::ALONE.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = crate::pad::start() else { return }; unsafe { everything(&s, true); let list = (s.hid_enumerate)(0, 0); let mut at = list.cast::<Info>(); let (mut n, mut known) = (0, 0); while let Some(i) = at.as_ref() { at = i.next; n += 1; known += (i.page > 0 && !i.path.is_null() && CStr::from_ptr(i.path).to_bytes().starts_with(b"\\\\?\\")) as i32; } println!("{n} devices"); if cfg!(windows) { assert!(n > 0, "SDL hides the devices"); assert_eq!(n, known); } /* elsewhere a computer may have none, and their paths look different */ (s.hid_free_enumeration)(list); let mut d = Depths::default(); d.step(&s); d.step(&s); println!("with depth: {:?}", d.name()); d.close(&s); } }
}
