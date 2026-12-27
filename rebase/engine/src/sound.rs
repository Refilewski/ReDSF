//! The sound of rain and thunder, made from noise on the spot. The engine has no other sound yet. Played by winmm.dll of Windows; without a sound card nothing happens
use crate::smoke::Random;
use std::{ffi::{c_char, c_void}, sync::{atomic::{AtomicU32, Ordering::Relaxed}, Arc, Mutex}};

#[repr(C)] struct Format { tag: u16, channels: u16, rate: u32, bytes: u32, block: u16, bits: u16, extra: u16 }
#[repr(C)] struct Header { data: *mut i16, size: u32, got: u32, user: usize, flags: u32, loops: u32, next: *mut c_void, spare: usize }
#[link(name = "kernel32")] extern "system" { fn LoadLibraryA(n: *const c_char) -> *mut c_void; fn GetProcAddress(m: *mut c_void, n: *const c_char) -> *const c_void; }
const RATE: f64 = 22050.; const BLOCK: usize = 1024;

/// One thunder: seconds since it began (below 0: the sound is still on its way), metres from it
struct Clap { t: f64, far: f64, seed: f64 }
#[derive(Default)] struct Shared { rain: AtomicU32, new: Mutex<Vec<f64>>, off: AtomicU32 }
pub struct Sound(Arc<Shared>);
impl Drop for Sound { fn drop(&mut self) { self.0.off.store(1, Relaxed); } }
impl Sound {
    pub fn new() -> Sound { let s = Arc::new(Shared::default()); let t = s.clone(); std::thread::spawn(move || play(&t)); Sound(s) }
    /// How loud the rain is, 0-1
    pub fn rain(&self, much: f64) { self.0.rain.store((much * 1000.) as u32, Relaxed); }
    /// A lightning so many metres away: heard later, 343 m each second
    pub fn thunder(&self, far: f64) { if let Ok(mut l) = self.0.new.lock() { l.push(far); } }
}
fn play(s: &Shared) {
    unsafe {
        let lib = LoadLibraryA(c"winmm.dll".as_ptr()); if lib.is_null() { return; } let get = |n: *const c_char| GetProcAddress(lib, n); let (open, ready, write, close) = (get(c"waveOutOpen".as_ptr()), get(c"waveOutPrepareHeader".as_ptr()), get(c"waveOutWrite".as_ptr()), get(c"waveOutReset".as_ptr())); if [open, ready, write, close].iter().any(|p| p.is_null()) { return; }
        let open: unsafe extern "system" fn(*mut *mut c_void, u32, *const Format, usize, usize, u32) -> u32 = std::mem::transmute(open); let give: [unsafe extern "system" fn(*mut c_void, *mut Header, u32) -> u32; 2] = [std::mem::transmute(ready), std::mem::transmute(write)]; let stop: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(close);
        let f = Format { tag: 1, channels: 1, rate: RATE as u32, bytes: RATE as u32 * 2, block: 2, bits: 16, extra: 0 }; let mut h = std::ptr::null_mut(); if open(&mut h, !0, &f, 0, 0, 0) != 0 { return; }
        let mut data = vec![vec![0i16; BLOCK]; 4]; let mut heads: Vec<Header> = data.iter_mut().map(|d| Header { data: d.as_mut_ptr(), size: BLOCK as u32 * 2, got: 0, user: 0, flags: 0, loops: 0, next: std::ptr::null_mut(), spare: 0 }).collect();
        let size = std::mem::size_of::<Header>() as u32; for q in &mut heads { give[0](h, q, size); q.flags |= 1; } let mut mix = Mix::new();
        while s.off.load(Relaxed) == 0 {
            for i in 0..heads.len() { if std::ptr::read_volatile(&heads[i].flags) & 1 == 0 { continue; } if let Ok(mut l) = s.new.lock() { for far in l.drain(..) { mix.add(far); } } mix.fill(&mut data[i], s.rain.load(Relaxed) as f64 / 1000.); heads[i].flags &= !1; give[1](h, &mut heads[i], size); }
            std::thread::sleep(std::time::Duration::from_millis(12));
        } stop(h);
    }
}
struct Mix { rnd: Random, claps: Vec<Clap>, rain: f64, low: [f64; 4], hiss: [f64; 2], wave: f64 }
impl Mix {
    fn new() -> Mix { Mix { rnd: Random(0x9E3779B97F4A7C15), claps: vec![], rain: 0., low: [0.; 4], hiss: [0.; 2], wave: 0. } }
    fn add(&mut self, far: f64) { let seed = self.rnd.next() * 100.; if self.claps.len() < 4 { self.claps.push(Clap { t: -far / 343., far, seed }); } }
    fn fill(&mut self, out: &mut [i16], rain: f64) {
        for o in out {
            let n = self.rnd.next() * 2. - 1.; self.rain += (rain - self.rain) * 1e-4; self.wave += 1. / RATE;
            // rain: high noise without its lowest part, a little uneven
            self.hiss[0] += (n - self.hiss[0]) * 0.55; self.hiss[1] += (self.hiss[0] - self.hiss[1]) * 0.09; let mut y = (self.hiss[0] - self.hiss[1]) * self.rain * 0.10 * (1. + 0.2 * (self.wave * 0.7).sin() * (self.wave * 0.23).sin());
            // thunder: the same noise, but only its low part; a near one begins with a crack, a far one only rolls
            if !self.claps.is_empty() {
                let (mut roll, mut crack) = (0., 0.); for c in &mut self.claps { c.t += 1. / RATE; if c.t < 0. { continue; } let near = (1200. / c.far).min(1.2); let long = 2.2 + c.far / 1500.; let beat = 0.55 + 0.45 * (c.t * 5.1 + c.seed).sin() * (c.t * 2.3 + c.seed * 1.7).sin(); roll += near.sqrt() * (1. - (-c.t * 9.).exp()) * (-c.t / long).exp() * beat; crack += (near - 0.45).max(0.) * ((-c.t * 14.).exp() + 0.5 * (-(c.t - 0.18).abs() * 30.).exp()); }
                self.low[0] += (n - self.low[0]) * 0.030; self.low[1] += (self.low[0] - self.low[1]) * 0.030; self.low[2] += (n - self.low[2]) * 0.25; y += self.low[1] * roll * 5.2 + self.low[2] * crack * 0.7; self.claps.retain(|c| c.t < 12. + c.far / 1000.);
            }
            *o = (y.tanh() * 26000.) as i16;
        }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn thunder() { let mut m = Mix::new(); let mut b = vec![0i16; 22050]; m.fill(&mut b, 0.); assert!(b.iter().all(|x| *x == 0)); m.add(343.); let loud = |b: &[i16]| (b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / b.len() as f64).sqrt(); m.fill(&mut b, 0.); let before = loud(&b[..20000]); m.fill(&mut b, 0.); let after = loud(&b); for _ in 0..14 { m.fill(&mut b, 0.); } println!("{before:.0} {after:.0} {:.0}", loud(&b)); assert!(before == 0. && after > 1500. && loud(&b) == 0. && m.claps.is_empty()); }
}
