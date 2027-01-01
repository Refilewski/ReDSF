//! The wipers of a car. The game draws them as a part of the body and never moves them (it has no rain). Here each one is found by its shape, a loose piece, long and thin, at the foot of the windscreen, and from then on it is moved as the needles of the dashboard are (`Gauge`).
use crate::{cars::{Gauge, Kind, Material, NEEDLE}, math::*};
use std::{collections::HashMap, sync::atomic::{AtomicU32, Ordering}};

/// The kind of such a Gauge; the game's own go from 1 to 8
pub const WIPER: u32 = 100;
/// Where all wipers are in their stroke, 0 to 1
static STROKE: AtomicU32 = AtomicU32::new(0);
pub fn stroke() -> f64 { f32::from_bits(STROKE.load(Ordering::Relaxed)) as f64 }
/// Once a picture. rain: 0 none, 1 rain, 2 a storm. They always finish the stroke they began. Gives the new phase
pub fn step(phase: f64, rain: f64, dt: f64) -> f64 {
    let next = phase + dt * if rain > 1. { 1.15 } else { 0.8 }; let next = if rain > 0. { next.fract() } else if phase <= 0. || next >= 1. { 0. } else { next };
    STROKE.store(((0.5 - 0.5 * (next * std::f64::consts::TAU).cos()) as f32).to_bits(), Ordering::Relaxed); next
}
/// A triangle of the windscreen: its middle and the way out
struct Pane(V3, V3);
fn points(m: &Material) -> impl Iterator<Item = V3> + '_ { m.verts.chunks_exact(9).map(|v| [v[0] as f64, v[1] as f64, v[2] as f64]) }
/// Finds them, gives their points the part NEEDLE + i and adds what they turn on. side: where the driver sits, -1 or 1
pub fn find(all: &mut [Material], gauges: &mut Vec<Gauge>, side: f64) {
    // the windscreen: of the loose pieces of glass that look ahead and up the biggest one; headlights have glass too
    let mut panes: Vec<Pane> = vec![]; let mut most = 0.; for m in all.iter().filter(|m| m.kind == Kind::Glass) {
        let p: Vec<V3> = points(m).collect(); let every: Vec<usize> = (0..p.len() / 3).collect(); for tris in pieces(&p, &every) { let (mut one, mut area) = (vec![], 0.);
            for t in tris { let t = &p[t * 3..t * 3 + 3]; let n = cross(sub(t[1], t[0]), sub(t[2], t[0])); let big = len(n); if big < 1e-5 { continue; } let n = mulk(n, if n[1] < 0. { -1. } else { 1. } / big); if n[2] > 0.25 && n[1] > 0.2 && n[0].abs() < 0.6 { area += big / 2.; one.extend([Pane(mulk(add(add(t[0], t[1], 1.), t[2], 1.), 1. / 3.), n), Pane(t[0], n), Pane(t[1], n), Pane(t[2], n)]); } }
            if area > most { most = area; panes = one; } } }
    if most < 0.25 { return; } let (low, high) = panes.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0[1]), a.1.max(p.0[1]))); let (back, front) = panes.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0[2]), a.1.max(p.0[2])));
    // every slim loose piece at the foot of it: blades, arms and joints are pieces of their own, in several materials and levels of detail
    struct Bit { m: usize, tris: Vec<usize>, v: Vec<V3>, lo: V3, hi: V3, whole: Option<Gauge> } let mut bits: Vec<Bit> = vec![];
    for (k, m) in all.iter().enumerate().filter(|(_, m)| m.kind != Kind::Glass) {
        let p: Vec<V3> = points(m).collect(); let near: Vec<usize> = (0..p.len() / 3).filter(|t| p[t * 3..t * 3 + 3].iter().all(|v| v[1] > low - 0.15 && v[1] < low + (high - low) * 0.5 && v[2] > back - 0.1 && v[2] < front + 0.25)).collect();
        for tris in pieces(&p, &near) { if tris.len() > 260 { continue; } let v: Vec<V3> = tris.iter().flat_map(|t| [p[t * 3], p[t * 3 + 1], p[t * 3 + 2]]).collect(); let (lo, hi) = span(&v); let d = sub(hi, lo); if d[0] > 0.95 || d[1] > 0.22 || d[2] > 0.4 { continue; } let whole = if tris.len() < 6 { None } else { wiper(&v, &panes, side, 0.085) }; bits.push(Bit { m: k, tris, v, lo, hi, whole }); }
    }
    bits.sort_by(|a, b| (b.hi[0] - b.lo[0]).total_cmp(&(a.hi[0] - a.lo[0]))); let mid = |b: &Bit| mulk(add(b.lo, b.hi, 1.), 0.5); let holds = |b: &Bit, p: V3| (0..3).all(|k| p[k] > b.lo[k] - 0.06 && p[k] < b.hi[k] + 0.06);
    // at most two, whose middles do not lie at each other; every other piece goes with the one whose line it is closest to
    let mut seeds: Vec<usize> = vec![]; for i in 0..bits.len() { if seeds.len() < 2 && bits[i].whole.is_some() && !seeds.iter().any(|s| len(sub(mid(&bits[*s]), mid(&bits[i]))) < 0.28 && (holds(&bits[*s], mid(&bits[i])) || holds(&bits[i], mid(&bits[*s])))) { seeds.push(i); } }
    let line = |s: usize, p: V3| { let (a, b) = ends(&bits[s].v, side); let u = sub(b, a); let k = clamp(dot(sub(p, a), u) / dot(u, u), -0.35, 1.25); len(sub(p, add(a, u, k))) }; let off = |s: usize, b: &Bit| b.v.iter().map(|p| line(s, *p)).sum::<f64>() / b.v.len() as f64;
    let whose: Vec<Option<usize>> = (0..bits.len()).map(|i| seeds.iter().position(|s| *s == i).or_else(|| { let b = &bits[i]; seeds.iter().enumerate().filter(|(_, s)| holds(&bits[**s], mid(b)) || b.whole.is_some() && holds(b, mid(&bits[**s]))).map(|(k, s)| (k, off(*s, b))).filter(|q| q.1 < 0.1).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) })).collect();
    for (k, s) in seeds.iter().enumerate() { let v: Vec<V3> = (0..bits.len()).filter(|i| whose[*i] == Some(k)).flat_map(|i| bits[i].v.iter().copied()).collect(); let part = NEEDLE + gauges.len() as u16; gauges.push(wiper(&v, &panes, side, 0.15).or(bits[*s].whole).unwrap()); for (b, _) in bits.iter().zip(&whose).filter(|q| *q.1 == Some(k)) { for t in &b.tris { for k in 0..3 { all[b.m].bend[t * 3 + k].part = part; } } } }
}
/// The end of it on the driver's side and the other one
fn ends(v: &[V3], side: f64) -> (V3, V3) { let (lo, hi) = span(v); let end = |s: f64| { let x = if s > 0. { hi[0] } else { lo[0] }; let near: Vec<&V3> = v.iter().filter(|p| (p[0] - x).abs() < 0.05).collect(); mulk(near.iter().fold([0.; 3], |a, p| add(a, **p, 1.)), 1. / near.len() as f64) }; (end(side), end(-side)) }
fn span(v: &[V3]) -> (V3, V3) { v.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |a, p| (std::array::from_fn(|k| a.0[k].min(p[k])), std::array::from_fn(|k| a.1[k].max(p[k])))) }
/// The triangles that hang together, of those in `of`
fn pieces(p: &[V3], of: &[usize]) -> Vec<Vec<usize>> {
    fn top(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i]; } i } let (mut names, mut up): (HashMap<[i32; 3], usize>, Vec<usize>) = Default::default(); let mut who = vec![];
    for &t in of { let n = [0, 1, 2].map(|k| *names.entry(p[t * 3 + k].map(|x| (x * 2000.).round() as i32)).or_insert_with(|| { up.push(up.len()); up.len() - 1 })); let a = top(&mut up, n[0]); for k in &n[1..] { let b = top(&mut up, *k); up[b] = a; } who.push(n[0]); }
    let mut piles: std::collections::BTreeMap<usize, Vec<usize>> = Default::default(); for (t, n) in of.iter().zip(&who) { piles.entry(top(&mut up, *n)).or_default().push(*t); } piles.into_values().collect()
}
/// Is this piece a wiper: what it turns on
fn wiper(v: &[V3], panes: &[Pane], side: f64, slim: f64) -> Option<Gauge> {
    let (lo, hi) = span(v); let d = sub(hi, lo); if !(0.34..1.15).contains(&d[0]) || d[1] > 0.22 || d[2] > 0.4 { return None; }
    let (foot, tip) = ends(v, side); let along = norm(sub(tip, foot)); let long = len(sub(tip, foot));
    // thin: nothing of it is far from the line between its ends
    if v.iter().any(|p| { let q = sub(*p, foot); len(sub(q, mulk(along, dot(q, along)))) > slim }) { return None; }
    let mid = mulk(add(foot, tip, 1.), 0.5); let close = panes.iter().min_by(|a, b| len(sub(a.0, mid)).total_cmp(&len(sub(b.0, mid))))?; if len(sub(close.0, mid)) > 0.3 || dot(sub(mid, close.0), close.1).abs() > 0.03 { return None; }
    // it turns in the plane of the glass, and the tip stays on the glass
    let n = norm(sub(close.1, mulk(along, dot(close.1, along)))); let mut g = Gauge { at: foot, axis: n, kind: WIPER, sweep: 0. }; let up = norm(sub([0., 1., 0.], mulk(n, n[1]))); let turn = if dot(cross(n, along), up) > 0. { 1. } else { -1. };
    for a in (5..=80).step_by(5) { let r = (a as f64).to_radians() * turn; let t = add(add(foot, along, long * r.cos()), cross(n, along), long * r.sin()); let roof = panes.iter().filter(|q| (q.0[0] - t[0]).abs() < 0.16).map(|q| dot(sub(q.0, foot), up)).fold(f64::MIN, f64::max); if dot(sub(t, foot), up) > roof - 0.03 { break; } g.sweep = a as f64 * turn; }
    (g.sweep.abs() >= 30.).then_some(g)
}
/// Is a point with this part on a wiper
pub fn on(gauges: &[Gauge], part: u16) -> bool { part >= NEEDLE && part != u16::MAX && gauges.get((part - NEEDLE) as usize).is_some_and(|g| g.kind == WIPER) }

#[cfg(test)] mod tests { use super::*;
    #[test] fn they_finish_their_stroke() { let mut p = 0.; for _ in 0..30 { p = step(p, 1., 1. / 60.); } assert!(p > 0.3 && stroke() > 0.5); for _ in 0..90 { p = step(p, 0., 1. / 60.); } assert!(p == 0. && stroke() == 0.); }
    /// Needs the game: most cars have them, and turned up they are still over the glass
    #[test] fn cars_have_wipers() {
        let Some(game) = crate::data::find_game() else { println!("no game here"); return }; let g = crate::data::garage(&game).unwrap(); let n = g.list.len(); let found: Vec<(u32, String, usize, Vec<f64>)> = crate::jobs::all(n.div_ceil(4), |i| { let i = &g.list[i * 4]; let c = g.load(i.id, 0).unwrap(); let w: Vec<f64> = c.gauges.iter().filter(|g| g.kind == WIPER).map(|g| g.sweep).collect(); (i.id, i.model.clone(), w.len(), w) });
        for f in &found { println!("{} {}: {:?}", f.0, f.1, f.3); } let with = found.iter().filter(|f| f.2 > 0).count(); println!("{with} of {}", found.len()); assert!(with * 10 > found.len() * 5);
        let c = g.load(62, 0).unwrap(); let w: Vec<&Gauge> = c.gauges.iter().filter(|g| g.kind == WIPER).collect(); assert_eq!(w.len(), 2); assert!(w.iter().all(|g| g.sweep.abs() > 30. && g.axis[1] > 0.2));
    }
}
