//! The films and the pictures of the game's own menus, sharper than they are in its files. The films are made once, on the player's computer and from their own copy of the game, during the installation (`Work`), and lie beside the program in `films-hd`.
//! The pictures are made larger each time they are read. Whatever goes wrong: the game's own are used, a line in the log says why.
use crate::{data, jobs, log, png::Image, system};
use std::{fs, io::{BufRead, BufReader}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::{atomic::{AtomicU8, Ordering::Relaxed}, Arc, Mutex}, time::{Duration, Instant}};

/// The films that are made: where they lie in the game, how many pictures they have
pub const FILMS: [(&str, usize); 2] = [("ubisoft.bik", 359), ("cinematics/menus_bg.bik", 733)];
pub const SIZE: (usize, usize) = (2560, 1440); const FILE: &str = "sharper.txt"; const DIR: &str = "films-hd";

/// Is it wanted: what was chosen, otherwise yes in the Modern menu. Original stays as the game is until somebody asks for more
pub fn on() -> bool {
    static NOW: AtomicU8 = AtomicU8::new(0); let text = data::own(FILE).and_then(|f| fs::read_to_string(f).ok()); // read anew: another thread may have kept it just now
    if crate::safe::on() { return false; } let v = match text.as_deref().map(str::trim) { Some("yes") => true, Some("no") => false, _ => !data::old_menu() }; if NOW.swap(1 + v as u8, Relaxed) != 1 + v as u8 { log::note(&format!("sharper films and pictures: {v}")); } v
}
pub fn keep(on: bool) { if let Some(f) = data::own(FILE) { let _ = fs::write(f, if on { "yes" } else { "no" }); } }
fn place(film: &str) -> Option<PathBuf> { Some(data::own(DIR)?.join(Path::new(&film.replace('\\', "/")).file_name()?).with_extension("mp4")) }
/// The sharper copy of a film, when it is wanted and there. It gets its name only when it is whole
pub fn film(name: &str) -> Option<PathBuf> { let f = place(name)?; (f.is_file() && on()).then_some(f) }
/// Is there something to make, and ffmpeg to make it with
pub fn possible() -> bool { let mut c = Command::new("ffmpeg"); c.arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()); !cfg!(target_os = "android") && !missing().is_empty() && system::quiet(&mut c).status().is_ok_and(|s| s.success()) }
fn missing() -> Vec<(&'static str, usize)> { FILMS.into_iter().filter(|f| place(f.0).is_some_and(|p| !p.is_file())).collect() }

/// The making of the films, behind everything else. Dropped before the end: nothing half done stays
pub struct Work { said: Arc<Mutex<State>>, since: Instant }
#[derive(Default)] struct State { done: usize, all: usize, over: bool, stop: bool, child: Option<Child> }
impl Work {
    /// None: there is nothing to make
    pub fn start(game: &Path) -> Option<Work> {
        let todo = missing(); if todo.is_empty() || cfg!(target_os = "android") { return None; } let said = Arc::new(Mutex::new(State { all: todo.iter().map(|f| f.1).sum(), ..State::default() })); let (told, game) = (said.clone(), game.to_path_buf());
        std::thread::spawn(move || { for (name, n) in todo { let before = lock(&told).done; if let Err(e) = make(&game, name, &told) { if !lock(&told).stop { log::note(&format!("the sharper film {name}: {e}; the game's own is shown")); } } let mut s = lock(&told); s.done = before + n; if s.stop { break; } } lock(&told).over = true; });
        Some(Work { said, since: Instant::now() })
    }
    /// How much is done, 0 to 1; None: it is over, or takes so long that nobody should wait for it
    pub fn much(&self) -> Option<f64> { let s = lock(&self.said); (!s.over && self.since.elapsed() < Duration::from_secs(90)).then(|| (s.done as f64 / s.all.max(1) as f64).min(1.)) }
    /// Not waited for any more, but made to the end
    pub fn leave(self) { std::mem::forget(self); }
}
impl Drop for Work { fn drop(&mut self) { let mut s = lock(&self.said); s.stop = true; if let Some(c) = &mut s.child { let _ = c.kill(); } } }
fn lock(s: &Mutex<State>) -> std::sync::MutexGuard<'_, State> { s.lock().unwrap_or_else(|e| e.into_inner()) }

/// The blocks and the noise of the compression away, twice as wide and high, the edges clearer, dark areas without steps
fn make(game: &Path, name: &str, told: &Mutex<State>) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string(); let to = place(name).ok_or("no place for it")?; fs::create_dir_all(to.parent().ok_or("no place for it")?).map_err(e)?; let half = to.with_extension("part"); let before = lock(told).done; let t = Instant::now();
    let sharpen = format!("deblock=filter=weak:block=8,hqdn3d=1.2:1:3:3,scale={}:{}:flags=lanczos+accurate_rnd+full_chroma_int,cas=0.55,deband=1thr=0.012:2thr=0.012:3thr=0.012:range=12,format=yuv420p", SIZE.0, SIZE.1);
    let mut c = Command::new("ffmpeg"); c.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-progress", "pipe:1", "-i"]).arg(data::film_of(game, name)?);
    c.args(["-map", "0:v:0", "-vf", &sharpen, "-fps_mode", "passthrough", "-c:v", "libx264", "-preset", "veryfast", "-crf", "16", "-tune", "film", "-g", "30", "-f", "mp4"]).arg(&half).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()); system::quiet(&mut c);
    let mut child = c.spawn().map_err(|e| format!("ffmpeg: {e}"))?; let out = child.stdout.take(); { let mut s = lock(told); if s.stop { let _ = child.kill(); } s.child = Some(child); }
    let mut n = 0; for l in out.into_iter().flat_map(|o| BufReader::new(o).lines().map_while(Result::ok)) { if let Some(x) = l.strip_prefix("frame=").and_then(|x| x.trim().parse::<usize>().ok()) { n = x; lock(told).done = before + n; } }
    let child = lock(told).child.take(); let ok = child.is_some_and(|mut c| c.wait().is_ok_and(|s| s.success())); let all = FILMS.iter().find(|f| f.0 == name).map_or(0, |f| f.1);
    if !ok || n < all { let _ = fs::remove_file(&half); return Err(format!("ffmpeg made {n} of {all} pictures")); } fs::rename(&half, &to).map_err(e)?; log::note(&format!("the sharper film {name} took {:.1} s", t.elapsed().as_secs_f64())); Ok(())
}

/// A picture of the interface twice as large, when that is wanted. Large ones stay as they are
pub fn picture(p: Image) -> Image { if p.w.max(p.h) > 1024 || p.w.min(p.h) < 8 || p.px.len() != p.w * p.h * 4 || !on() { p } else { twice(&p) } }
/// By Lanczos, three points each way; a little clearer at the edges, and never lighter or darker than the points around, so that nothing rings
pub fn twice(p: &Image) -> Image {
    let sinc = |x: f32| if x.abs() < 1e-5 { 1. } else { let x = x * std::f32::consts::PI; x.sin() / x }; let weights = [-0.25f32, 0.25].map(|off| { let mut w: [f32; 6] = std::array::from_fn(|i| { let x = (i as f32 - 2.) - off.rem_euclid(1.); sinc(x) * sinc(x / 3.) }); let s: f32 = w.iter().sum(); w.iter_mut().for_each(|x| *x /= s); w });
    let (w, h) = (p.w, p.h); let from: Vec<[f32; 4]> = p.px.chunks_exact(4).map(|q| { let a = q[3] as f32 / 255.; [q[0] as f32 * a, q[1] as f32 * a, q[2] as f32 * a, q[3] as f32] }).collect(); let at = |x: isize, y: isize| from[y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize];
    let rows = jobs::all(h * 2, |y| { let (up, wy) = ((y as isize - 1).div_euclid(2), &weights[y % 2]); let mut out = Vec::with_capacity(w * 8); for x in 0..w * 2 {
        let (left, wx) = ((x as isize - 1).div_euclid(2), &weights[x % 2]); let mut c = [0f32; 4]; for (j, v) in wy.iter().enumerate() { for (i, u) in wx.iter().enumerate() { let q = at(left + i as isize - 2, up + j as isize - 2); for k in 0..4 { c[k] += q[k] * u * v; } } }
        let near = [at(left, up), at(left + 1, up), at(left, up + 1), at(left + 1, up + 1)]; let mid: [f32; 4] = std::array::from_fn(|k| near.iter().map(|q| q[k]).sum::<f32>() / 4.);
        for k in 0..4 { let (lo, hi) = near.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q[k]), b.max(q[k]))); c[k] = (c[k] + 0.35 * (c[k] - mid[k])).clamp(lo, hi); }
        let a = c[3] / 255.; out.extend(if a > 0. { [c[0] / a, c[1] / a, c[2] / a, c[3]].map(|v| (v + 0.5).clamp(0., 255.) as u8) } else { [0; 4] }); } out });
    Image { w: w * 2, h: h * 2, px: rows.concat() }
}
#[cfg(test)] mod tests {
    use super::*;
    /// A flat picture stays flat, an edge stays where it is and gets steeper, nothing rings beside it
    #[test] fn twice_as_large() {
        let flat = Image { w: 9, h: 8, px: [10, 200, 30, 128].repeat(72) }; let t = twice(&flat); assert_eq!((t.w, t.h), (18, 16)); assert!(t.px.chunks_exact(4).all(|q| q.iter().zip([10, 200, 30, 128]).all(|(a, b)| a.abs_diff(b) <= 1)));
        let px: Vec<u8> = (0..16 * 16).flat_map(|i| { let v = if i % 16 < 8 { 40 } else { 220 }; [v, v, v, 255] }).collect(); let t = twice(&Image { w: 16, h: 16, px }); let row: Vec<u8> = t.px[16 * 32 * 4..][..32 * 4].chunks_exact(4).map(|q| q[0]).collect();
        assert!(row.windows(2).all(|w| w[0] <= w[1]) && row[14] == 40 && row[17] == 220 && row[15] < 85 && row[16] > 175, "{row:?}");
    }
    #[test] fn without_a_copy_the_games_own() { assert!(place("cinematics\\menus_bg.bik").is_none_or(|p| p.ends_with("films-hd/menus_bg.mp4"))); assert!(film("no such film.bik").is_none()); }
}
