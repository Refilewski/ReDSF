//! Height of the building walls. The game has no height maps, so the height is guessed from the drawing of each facade tile; the method comes from facade-relief.py of our former graphics mod (tag mod-final).
//!   cornice: bright edge above, dark below (light comes from above): the brightness added up from top to bottom      frame: next to the glass, in another colour than the wall
//!   stripe: sheet metal and railings, bright is higher      joint: a thin dark line, lower      glass: set back into the wall
use crate::{gpu::*, pack::Dds, vk::VK_FORMAT_R8_UNORM};

const N: usize = 112; const EDGE: usize = 8; const TILE: usize = N + 2 * EDGE; const SIDE: usize = 4096;
/// Highest above the wall and deepest below it, in metres. The sum is RELIEF in surface.glsl
const TOP: f32 = 0.10; const LOW: f32 = 0.12; const GLASS: f32 = -0.10; const BAR: f32 = -0.07;
/// Machines, posters and signs
const SIGNS: std::ops::Range<usize> = 320..448;
type Tile = Vec<f32>;

/// Goes over the edges to the other side of the tile, which repeats
fn mix(x: &[f32], down: bool, r: usize, start: f32, f: impl Fn(f32, f32, usize) -> f32) -> Tile {
    let mut out = vec![start; N * N];
    if down { for t in 0..=2 * r { for y in 0..N { let from = (y + N * 2 + t - r) % N * N; for (o, v) in out[y * N..][..N].iter_mut().zip(&x[from..from + N]) { *o = f(*o, *v, t); } } } }
    else { let mut wide = vec![0.; N + 2 * r]; for y in 0..N { for (i, w) in wide.iter_mut().enumerate() { *w = x[y * N + (i + N * 2 - r) % N]; } for t in 0..=2 * r { for (o, v) in out[y * N..][..N].iter_mut().zip(&wide[t..t + N]) { *o = f(*o, *v, t); } } } }
    out
}
fn blur(x: &[f32], sy: f32, sx: f32) -> Tile {
    let one = |x: &[f32], down, s: f32| { let r = (s * 3.).ceil() as usize; let k: Vec<f32> = (0..=2 * r).map(|i| (-0.5 * ((i as f32 - r as f32) / s).powi(2)).exp()).collect(); let sum: f32 = k.iter().sum(); mix(x, down, r, 0., |a, b, t| a + b * k[t] / sum) }; one(&one(x, true, sy), false, sx)
}
fn most(x: &[f32], r: usize) -> Tile { mix(&mix(x, true, r, f32::MIN, |a, b, _| a.max(b)), false, r, f32::MIN, |a, b, _| a.max(b)) }
fn least(x: &[f32], r: usize) -> Tile { mix(&mix(x, true, r, f32::MAX, |a, b, _| a.min(b)), false, r, f32::MAX, |a, b, _| a.min(b)) }
fn median(mut v: Vec<f32>) -> f32 { let m = v.len() / 2; if v.is_empty() { 0. } else { *v.select_nth_unstable_by(m, f32::total_cmp).1 } }
fn step(x: f32, a: f32, b: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) }
fn map(a: &[f32], b: &[f32], f: impl Fn(f32, f32) -> f32) -> Tile { a.iter().zip(b).map(|(a, b)| f(*a, *b)).collect() }

/// px: RGBA of the tile without its border. The result: depth under the highest point, 0 to 1
fn tile(px: &[[u8; 4]], place: usize) -> Tile {
    let c = |p: &[u8; 4], i: usize| p[i] as f32 / 255.; let glass: Tile = px.iter().map(|p| (c(p, 3) * 5. - 2.75).clamp(0., 1.)).collect(); let open = most(&least(&glass, 1), 1); let glass = map(&glass, &open, |g, o| if o > 0.2 { g } else { 0. }); // without single pixels
    let wall: Tile = glass.iter().map(|g| 1. - g).collect(); let pane: Tile = glass.iter().map(|g| (*g > 0.5) as u32 as f32).collect();
    let mut lum: Tile = px.iter().map(|p| (0.3 * c(p, 0) + 0.59 * c(p, 1) + 0.11 * c(p, 2) + 0.03).log2()).collect(); let mid = median(lum.clone()); for (l, g) in lum.iter_mut().zip(&glass) { if *g > 0.5 { *l = mid; } } let mid = median(lum.clone()); // what is painted on the glass is not the wall
    // the wall is the most common colour outside of the glass
    let lab: Vec<[f32; 3]> = px.iter().zip(&lum).map(|(p, l)| [*l, c(p, 0) - c(p, 1), c(p, 1) - c(p, 2)]).collect(); let main: [f32; 3] = std::array::from_fn(|k| { let v: Tile = lab.iter().zip(&wall).filter(|q| *q.1 > 0.5).map(|q| q.0[k]).collect(); if v.len() > 50 { median(v) } else { 0. } });
    let other: Tile = lab.iter().map(|q| ((q[0] - main[0]).powi(2) + (7. * (q[1] - main[1])).powi(2) + (7. * (q[2] - main[2])).powi(2)).sqrt()).collect();
    let noise = median(map(&lum, &blur(&lum, 1.5, 1.5), |a, b| (a - b).abs()));
    let joint = map(&map(&least(&most(&lum, 2), 2), &lum, |a, b| step(a - b, 0.08 + 1.5 * noise, 0.4 + 1.5 * noise)), &wall, |a, w| a * w);
    let line = |down| mix(&mix(&joint, down, 4, f32::MAX, |a, b, _| a.min(b)), down, 4, f32::MIN, |a, b, _| a.max(b)); let joint = map(&line(true), &line(false), f32::max); // only what goes on for 9 pixels
    let near = most(&pane, 5); let between = least(&most(&pane, 4), 4); let frame: Tile = blur(&other, 0.7, 0.7).iter().enumerate().map(|(i, o)| (near[i] * step(*o, 0.25, 0.7)).max(between[i]) * wall[i]).collect();
    let bare = map(&lum, &frame, |l, f| l + (mid - l) * f); let band = blur(&map(&bare, &blur(&bare, 9., 9.), |a, b| a - b), 0.7, 5.); // a frame has its own height
    let sum = mix(&band, true, 42, 0., |a, b, t| { let d = 42. - t as f32; a + b * 0.5 * if d == 0. { 0. } else { d.signum() } * (-d.abs() / 7.).exp() }); let rest = median(sum.clone()); let cornice = map(&sum, &wall, |s, w| { let s = (s - rest) * w; s.signum() * step(s.abs(), 0.1, 1.1) });
    let stripe = map(&map(&blur(&lum, 0.6, 0.6), &blur(&lum, 4., 4.), |a, b| (a - b).signum() * step((a - b).abs(), 0.08 + 2. * noise, 0.6 + 2. * noise)), &wall, |a, w| a * w);
    let h: Tile = (0..N * N).map(|i| if pane[i] > 0. { GLASS } else { let h = 0.05 * frame[i] + 0.07 * cornice[i].max(0.) + 0.015 * cornice[i].min(0.) + 0.022 * stripe[i] - 0.028 * joint[i]; h + (BAR - h) * between[i] }).map(|h| if SIGNS.contains(&place) { 0.12 * h.max(-0.03) } else { h }).collect(); // a bar between two panes is thin: from the side a deep one would tear the picture of the window, and a letter or a fan is only painted
     blur(&h, 0.6, 0.6).iter().map(|h| (TOP - h.clamp(-LOW, TOP)) / (TOP + LOW)).collect()
}

/// Is there real glass in this tile, with a room behind it: smooth, not in single pixels, not warm like rust. 545 of the 1024 tiles, looked through by eye
fn room(px: &[[u8; 4]], place: usize) -> bool {
    if SIGNS.contains(&place) { return false; }
    let c = |k: usize| -> Tile { px.iter().map(|p| p[k] as f32 / 255.).collect() }; let a = c(3); let g: Tile = a.iter().map(|a| (*a > 0.62) as u32 as f32).collect(); let box_ = |x: &[f32]| { let one = |x: &[f32], down| mix(x, down, 1, 0., |a, b, _| a + b / 3.); one(&one(x, true), false) };
    let solid: Vec<bool> = box_(&g).iter().map(|v| *v > 0.99).collect(); let n = solid.iter().filter(|s| **s).count() as f32; let all: f32 = g.iter().sum(); let sum = |v: Tile| v.iter().zip(&solid).filter(|s| *s.1).map(|s| s.0).sum::<f32>() / n.max(1.);
    all > 0.04 * (N * N) as f32 && n > 0.45 * all && sum(map(&a, &box_(&a), |a, b| (a - b).abs())) < 0.05 && sum(map(&c(0), &c(2), |r, b| r - b)) < 0.12
}

/// The whole atlas: 32 x 32 tiles. The second part: 255 for tiles with windows that can be lit at night
pub fn heights(atlas: &Dds) -> Result<(Vec<u8>, Vec<u8>), String> {
    let i = atlas.rgba()?; if (i.w, i.h) != (SIDE, SIDE) { return Err("The atlas of the walls has a different size than expected".into()); } let mut out = vec![0u8; SIDE * SIDE]; let each = 4; // rows of tiles for one thread at a time
    let rooms: Vec<_> = (0..1024).map(|_| std::sync::atomic::AtomicU8::new(0)).collect(); let next = std::sync::Mutex::new(out.chunks_mut(SIDE * TILE * each).enumerate());
    std::thread::scope(|s| for _ in 0..8 { s.spawn(|| loop {
        let Some((n, part)) = next.lock().unwrap().next() else { return };
        for ty in 0..each { for tx in 0..SIDE / TILE {
            let from = (n * each + ty) * TILE; let px: Vec<[u8; 4]> = (0..N * N).map(|k| { let at = ((from + EDGE + k / N) * SIDE + tx * TILE + EDGE + k % N) * 4; i.px[at..at + 4].try_into().unwrap() }).collect(); let place = (n * each + ty) * 32 + tx; let h = tile(&px, place); if room(&px, place) { rooms[place].store(255, std::sync::atomic::Ordering::Relaxed); }
            for y in 0..TILE { for x in 0..TILE { part[(ty * TILE + y) * SIDE + tx * TILE + x] = (h[(y + N - EDGE) % N * N + (x + N - EDGE) % N] * 255. + 0.5) as u8; } }
        } }
    }); }); Ok((out, rooms.into_iter().map(|r| r.into_inner()).collect()))
}
/// To the graphics card. Seven sizes: in the next one a tile has two pixels
pub fn picture(h: &[u8]) -> Result<Image, String> { let i = Image::target(SIDE as u32, SIDE as u32, 6, VK_FORMAT_R8_UNORM)?; i.send(h, &[0], [0, 0, SIDE as u32, SIDE as u32, 1]); i.shrink(); Ok(i) }
