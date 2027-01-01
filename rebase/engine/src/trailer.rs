//! Trailers and towing: which car pulls which, how a towed one hangs on its place and what it does to the one in front. Addresses: Driver.exe 1.04
use crate::{collision::{hull, Land, P2}, data::Drive, math::*, roads::right, traffic::{size, Other}, vehicle::Vehicle};
/// Kinds of cars (table VSCT, byte 2; read at spec+0x48AC): a tractor unit, its trailer, a tow truck
pub const TRACTOR: u8 = 5; pub const TRAILER: u8 = 6; pub const TRUCK: u8 = 12;
/// A box the game collides with, seen from the car's own origin. bits: 1 off, 2 does not touch the world, 4 wall of a trailer, 8 guard against driving under
#[derive(Clone, Copy, Debug)] pub struct Block { pub mid: V3, pub axes: [V3; 3], pub half: V3, pub bits: u16 }
/// What the file of a car says about towing. hook: where it pulls (marked place 45), nose: where it is pulled (46)
#[derive(Clone, Debug, Default)] pub struct Tow { pub kind: u8, pub hook: Option<V3>, pub nose: Option<V3>, pub blocks: Vec<Block> }
/// The same for the traffic: measured from the road under the car, hook and nose where the game joins them
#[derive(Clone, Debug, Default)] pub struct Rig { pub kind: u8, pub hook: Option<V3>, pub nose: V3, /* from the origin of its shape down to the road */ pub up: f64, pub blocks: Vec<Block> }
/// How a car hangs on another. lead: its number, 0 the player's. off: how far its nose was from the hook when it was caught, left: how much of that is left (1 to 0). run, side: how fast its nose goes along and across it, behind the player; kick: pushes since the last step (N·s)
#[derive(Clone, Copy, Debug, Default)] pub struct Tie { pub lead: u64, pub off: V3, pub left: f64, pub run: f64, pub side: f64, pub kick: V3 }
/// The game's joint lets the towed one turn this far to each side (0x87BC30), and takes this long to pull the nose to the hook
pub const TURN: [f64; 2] = [1.9198621, 1.3089969]; const CATCH: f64 = 1.5; const G: f64 = 9.81;
/// What a tow truck hooks up when it touches it (0x8D93A0): places this near, no faster than this against each other, lighter than this, turning no faster, pointing the same way
const CLOSE: f64 = 2.; const SLOW: f64 = 20.; const LIGHT: f64 = 5000.; const SPIN: f64 = 2.; const SAME: f64 = 0.8;
/// Ours, not measured: rolling drag of the towed wheels, how hard the brakes of a trailer pull when the tractor brakes fully
const ROLL: f64 = 0.012; const BRAKE: f64 = 0.5;
/// Ours: no more than this part of its weight pushes the one in front sideways, the rest its own tyres take as they slide. Without it every quick curve folded the two together
const PUSH: f64 = 0.05;
impl Rig {
    /// 0x88E310: the hook of a tow truck lies 1.8 m further forward than its mark, the nose of a car that is no trailer 1.9 m further forward and a little lower, along a line from its rear wheel. A car without a mark takes its front bumper (the game does too; the exact place there is a guess)
    pub fn of(d: &Drive) -> Rig {
        let s = size(d); let up = s.wheel - d.hub_y; let t = &d.tow; let hook = t.hook.map(|h| [h[0], h[1] + up, h[2] + if t.kind == TRUCK { 1.8 } else { 0. }]);
        let mut nose = t.nose.unwrap_or([0., d.hub_y, d.max[2]]); nose[1] += up; if t.kind != TRAILER { let l = nose[2] - d.wheels.get(3).map_or(s.rear, |w| w.0[2].min(s.rear)); let k = 1. / (l * l + 0.2164435).sqrt(); nose[1] -= k * 0.88394624; nose[2] += l * k * 1.9; }
        Rig { kind: t.kind, hook, nose, up, blocks: t.blocks.iter().map(|b| Block { mid: [b.mid[0], b.mid[1] + up, b.mid[2]], ..*b }).collect() }
    }
    /// The box round the whole car
    pub fn main(&self) -> Option<&Block> { self.blocks.first() }
    /// The turning limit for what hangs on it
    fn limit(&self) -> f64 { TURN[(self.kind == TRUCK) as usize] }
}
/// A place on a car of the traffic, from its middle on the road
pub fn spot(c: &Other, p: V3) -> V3 { add(add(add(c.pos, c.x, p[0]), c.y, p[1]), c.z, p[2]) }
/// The same of the player's car, from the road under it
pub fn hitch(v: &Vehicle, rig: &Rig) -> Option<V3> { rig.hook.map(|h| v.world(sub([h[0], h[1] - rig.up, h[2]], v.com))) }
/// The boxes of a car of the traffic as it stands now: outline from above, lowest and highest point. The first one is the box round all, it counts only when there is no other
pub fn walls(c: &Other, rig: &Rig) -> Vec<(Vec<P2>, f64, f64)> {
    let n = rig.blocks.len(); rig.blocks.iter().enumerate().filter(|(i, b)| (*i > 0 || n == 1) && b.bits & 1 == 0).map(|(_, b)| { let all: Vec<V3> = (0..8).map(|k| { let s = |j: usize| if k >> j & 1 == 1 { b.half[j] } else { -b.half[j] }; spot(c, add(add(add(b.mid, b.axes[0], s(0)), b.axes[1], s(1)), b.axes[2], s(2))) }).collect();
        (hull(all.iter().map(|p| [p[0], p[2]]).collect()), all.iter().map(|p| p[1]).fold(f64::MAX, f64::min), all.iter().map(|p| p[1]).fold(f64::MIN, f64::max)) }).collect()
}
/// Puts a towed car where it has to be: its nose at the hook, its rear wheels on the road where they roll to. z: where the one in front looks, vel: how fast the hook moves
pub fn hang(c: &mut Other, rig: &Rig, lead: &Rig, to: V3, z: V3, vel: V3, land: &dyn Land, dt: f64) {
    let Some(tie) = &mut c.tow else { return }; if tie.left > 0. { tie.left = (tie.left - dt / CATCH).max(0.); } let k = tie.left * tie.left * (3. - 2. * tie.left); let to = add(to, tie.off, k); let now = spot(c, rig.nose); let long = rig.nose[2] - c.size.rear; let front = norm([z[0], 0., z[2]]);
    let far = len(sub(now, to)) > 4.; let axle = if far { add(to, front, -long) } else { add(c.pos, c.z, c.size.rear) }; let d = norm([to[0] - axle[0], 0., to[2] - axle[2]]);
    let turn = (d[0] * front[2] - d[2] * front[0]).atan2(dot(d, front)); let most = lead.limit(); let d = if turn.abs() > most { let (sin, cos) = (clamp(turn, -most, most)).sin_cos(); [front[0] * cos + front[2] * sin, 0., front[2] * cos - front[0] * sin] } else { d };
    let side = right(d); let axle = add(to, d, -long); let top = if far { to[1] + 1. } else { c.pos[1].max(to[1] - rig.nose[1]) + 1.5 }; let wide = c.size.hi[0].min(1.2) * 0.8; let h = |s: f64| { let q = add(axle, side, s); land.ground(q[0], q[2], top).map(|g| g.h) };
    let (l, r) = (h(-wide), h(wide)); let was = c.pos[1] + c.z[1] * c.size.rear; let g = match (l, r) { (Some(l), Some(r)) => (l + r) / 2., (Some(a), _) | (_, Some(a)) => a, _ => was }; let soft = 1. - (-dt * 26.).exp(); let g = if far { g } else { was + (g - was) * soft };
    let lean = match (l, r) { (Some(l), Some(r)) => clamp((r - l) / (2. * wide), -0.3, 0.3), _ => 0. }; let lean = if far { lean } else { let old = -c.x[1]; old + (lean - old) * soft };
    let up = (to[1] - g).atan2(long) - rig.nose[1].atan2(long); let (sin, cos) = clamp(up, -0.6, 0.6).sin_cos(); let (old, place) = (c.z, c.pos); c.z = [d[0] * cos, sin, d[2] * cos]; let s = norm([side[0], lean, side[2]]); c.x = norm(mulk(add(s, c.z, -dot(s, c.z)), -1.)); c.y = cross(c.z, c.x);
    c.pos = sub(to, sub(spot(c, rig.nose), c.pos)); if far { c.follow(vel, 0., dt); } else { let round = (old[2] * c.z[0] - old[0] * c.z[2]) / dt; c.follow(mulk(sub(c.pos, place), 1. / dt), round, dt); }
}
/// The player's car and the one behind it, for one step: the joint pushes both so that hook and nose go the same way. The towed one rolls on its own wheels, which do not slide sideways (the game drives it as a whole second car). brake: 0 to 1
pub fn pull(v: &mut Vehicle, own: &Rig, c: &mut Other, rig: &Rig, brake: f64, land: &dyn Land, dt: f64) {
    let (Some(to), Some(mut tie)) = (hitch(v, own), c.tow) else { return }; let (m, rear) = (c.size.mass, c.size.rear); let long = rig.nose[2] - rear; let z = norm([c.z[0], 0., c.z[2]]); let side = right(z); let r = sub(to, v.pos);
    if len(sub(spot(c, rig.nose), to)) > 4. { tie.run = dot(v.vel, z); tie.side = 0.; tie.left = 0.; }
    let (size, wide) = (c.size.hi[2] - c.size.lo[2], c.size.hi[0] - c.size.lo[0]); let round = m * ((size * size + wide * wide) / 12. + rear * rear); let heavy = round / (long * long); let turn = tie.side / long;
    tie.run += dot(tie.kick, z) / m - G * c.z[1] * dt; tie.side += dot(tie.kick, side) / heavy * 0.5 - m * tie.run * turn * (-rear / long) / heavy * dt; tie.kick = [0.; 3]; let drag = (G * (ROLL + if rig.kind == TRAILER { BRAKE * brake } else { 0. }) * dt).min(tie.run.abs()); tie.run -= drag * tie.run.signum();
    let mut room = PUSH * G * m * dt; let mut give = |v: &mut Vehicle, d: V3, j: f64| { let p = mulk(d, j); let across = dot(p, v.x); let held = clamp(across, -room, room); room -= held.abs(); let p = add(p, v.x, held - across); v.vel = add(v.vel, p, 1. / v.mass); let t = v.inv_inertia(cross(r, p)); v.ang = add(v.ang, t, 1.); }; let soft = |v: &Vehicle, d: V3| 1. / v.mass + dot(cross(v.inv_inertia(cross(r, d)), r), d);
    for _ in 0..2 { let j = (dot(v.vel_at(r), z) - tie.run) / (1. / m + soft(v, z)); give(v, z, -j); tie.run += j / m; let j = (dot(v.vel_at(r), side) - tie.side) / (1. / heavy + soft(v, side)); give(v, side, -j); tie.side += j / heavy; }
    give(v, [0., 1., 0.], -m * G * clamp(-rear / long, 0., 0.5) * dt); c.tow = Some(tie); let fast = v.vel_at(r); hang(c, rig, own, to, v.z, fast, land, dt); c.brake = brake > 0.1;
}
/// Does a tow truck catch this one? Where its nose is from the hook then
pub fn catches(v: &Vehicle, own: &Rig, c: &Other, rig: &Rig) -> Option<V3> {
    if own.kind != TRUCK || rig.kind == TRAILER || c.tow.is_some() { return None; } let off = sub(spot(c, rig.nose), hitch(v, own)?);
    (len(off) < CLOSE && len(sub(v.vel, c.vel())) <= SLOW && c.size.mass < LIGHT && c.spin_rate().abs() < SPIN && dot(v.x, c.x) >= SAME && dot(v.y, c.y) >= SAME && dot(v.z, c.z) >= SAME).then_some(off)
}
/// Is the player's car under a trailer (0x870EE0)? Its middle lower than the trailer's, half its width and two thirds of its length inside half the width and 0.7 of the length of the trailer. And is it through: nearer to the trailer's middle line than a quarter of its width
pub fn under(v: &Vehicle, own: &Rig, c: &Other, rig: &Rig) -> (bool, bool) {
    let (Some(a), Some(b)) = (own.main(), rig.main()) else { return (false, false) }; if rig.kind != TRAILER { return (false, false); } let mid = v.world(sub([a.mid[0], a.mid[1] - own.up, a.mid[2]], v.com)); let at = spot(c, b.mid); if mid[1] >= at[1] { return (false, false); }
    let flat = |m: V3, x: V3, z: V3, w: f64, l: f64| hull([[-w, -l], [w, -l], [w, l], [-w, l]].map(|[i, j]| { let p = add(add(m, x, i), z, j); [p[0], p[2]] }).to_vec());
    if crate::collision::overlap(&flat(mid, v.x, v.z, a.half[0] * 0.5, a.half[2] * 0.66), &flat(at, c.x, c.z, b.half[0] * 0.5, b.half[2] * 0.7)).is_none() { return (false, false); } (true, dot(sub(mid, at), c.x).abs() < 0.5 * b.half[0])
}

#[cfg(test)] mod tests { use super::*; use crate::{collision::{Solid, Surface, Wall}, traffic::Size, vehicle::{Input, STEP}};
    /// A plain that rises by `.0` per metre along z
    struct Plain(f64); impl Land for Plain { fn ground(&self, _: f64, z: f64, _: f64) -> Option<Surface> { Some(Surface { h: z * self.0, n: norm([0., 1., -self.0]), kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } }
    struct Pair { v: Vehicle, own: Rig, c: Other, rig: Rig }
    fn pair(lead: u32, behind: u32, land: &dyn Land) -> Option<Pair> {
        let dir = crate::data::need_game().ok()?; let g = crate::data::garage(&dir).unwrap(); let (a, b) = (g.load(lead, 0).unwrap().drive, g.load(behind, 0).unwrap().drive); let mut v = Vehicle::new(&a, land); v.place(land, [0.; 3], 0.); let (own, rig) = (Rig::of(&a), Rig::of(&b));
        let mut c = Other::stands(5, [0., 0., -60.], 1., 0., size(&b)); c.tow = Some(Tie::default()); pull(&mut v, &own, &mut c, &rig, 0., land, STEP); Some(Pair { v, own, c, rig })
    }
    impl Pair { fn run(&mut self, land: &dyn Land, i: Input, secs: f64) -> (f64, f64) { let (mut gap, mut bend) = (0f64, 0f64); for _ in 0..(secs / STEP) as usize { self.v.step(land, i); pull(&mut self.v, &self.own, &mut self.c, &self.rig, i.brake, land, STEP); gap = gap.max(len(sub(spot(&self.c, self.rig.nose), hitch(&self.v, &self.own).unwrap()))); let flat = |v: V3| norm([v[0], 0., v[2]]); bend = bend.max(dot(flat(self.v.z), flat(self.c.z)).clamp(-1., 1.).acos()); } (gap, bend) } }
    /// A tractor with its trailer and a tow truck with a car: they drive off, reach their speed, bend behind in a curve, straighten again and stop. Needs the game
    #[test] fn follows() {
        for (lead, behind, least) in [(286, 123, 30.), (287, 272, 60.)] { let land = Plain(0.); let Some(mut p) = pair(lead, behind, &land) else { return };
            let (gap, _) = p.run(&land, Input { gas: 1., ..Default::default() }, 25.); let top = len(p.v.vel) / 0.44704; println!("{lead}+{behind}: {top:.0} mph after 25 s, height {:.2}, towed {:.2?} up {:.3}", p.v.pos[1], p.c.pos, p.c.z[1]); assert!(gap < 0.01 && top > least, "{lead}: gap {gap}, {top:.0} mph");
            for _ in 0..100 { if p.v.speed() < 12. { break; } p.run(&land, Input { brake: 0.5, ..Default::default() }, 0.1); } let (_, bend) = p.run(&land, Input { gas: 0.3, steer: 0.6, ..Default::default() }, 5.); println!("  in the curve {:.0} degrees at {:.0} mph", bend.to_degrees(), len(p.v.vel) / 0.44704); assert!(bend > 0.15 && bend < 1.4, "{bend}");
            p.run(&land, Input { gas: 0.5, ..Default::default() }, 8.); let (_, bend) = p.run(&land, Input { gas: 0.5, ..Default::default() }, 1.); println!("  straight again {:.1} degrees", bend.to_degrees()); assert!(bend < 0.06, "{bend}"); let from = p.v.pos; let fast = len(p.v.vel); let mut t = 0.; while p.v.speed() > 0.3 && t < 9. { p.run(&land, Input { brake: 1., ..Default::default() }, 0.05); t += 0.05; } println!("  stops from {:.0} mph in {:.0} m", fast / 0.44704, len(sub(p.v.pos, from))); assert!(t < 4. && len(p.v.vel) < 1., "{t} s"); }
    }
    /// The weight behind is felt: the same tractor is slower with its trailer than alone, and slower still uphill
    #[test] fn weighs() {
        let go = |land: &Plain, tied: bool| -> Option<f64> { let mut p = pair(286, 123, land)?; for _ in 0..(8. / STEP) as usize { let i = Input { gas: 1., ..Default::default() }; p.v.step(land, i); if tied { pull(&mut p.v, &p.own, &mut p.c, &p.rig, 0., land, STEP); } } Some(len(p.v.vel)) };
        let (Some(alone), Some(tied), Some(hill)) = (go(&Plain(0.), false), go(&Plain(0.), true), go(&Plain(0.06), true)) else { return }; println!("after 8 s alone {alone:.1}, with the trailer {tied:.1}, uphill {hill:.1} m/s"); assert!(tied < alone * 0.9 && hill < tied * 0.9);
    }
    /// The middle of the flatbed can be driven under by a low car, not by a lorry, and not where its wheels are
    #[test] fn room_below() {
        let land = Plain(0.); let Some(p) = pair(286, 123, &land) else { return }; let g = crate::data::garage(&crate::data::need_game().unwrap()).unwrap();
        for (id, along, free) in [(62, 0., true), (62, -4.6, false), (272, 0., false)] { let d = g.load(id, 0).unwrap().drive; let own = Rig::of(&d); let mut v = Vehicle::new(&d, &land); let mid = add(p.c.pos, p.c.z, along); v.place(&land, mid, 90.); let hit = walls(&p.c, &p.rig).iter().any(|w| v.bump(&w.0, w.1, w.2, [0.; 3], 8000.).is_some()); v.place(&land, mid, 90.); let u = under(&v, &own, &p.c, &p.rig);
            println!("{id} at {along}: hit {hit}, under {u:?}"); assert_eq!(hit, !free, "{id} at {along}"); if free { assert_eq!(u, (true, true)); v.place(&land, add(mid, p.c.x, 6.), 90.); assert_eq!(under(&v, &own, &p.c, &p.rig), (false, false)); } }
    }
    /// A tow truck takes a car that touches it from behind and looks the same way, but not one across, too fast or too far
    #[test] fn hooks_up() {
        let land = Plain(0.); let Some(mut p) = pair(287, 272, &land) else { return }; p.c.tow = None; p.v.vel = [0.; 3]; assert!(catches(&p.v, &p.own, &p.c, &p.rig).is_some()); let set = p.c.clone();
        p.c.pos[2] -= 2.1; assert!(catches(&p.v, &p.own, &p.c, &p.rig).is_none(), "too far"); p.c = set.clone(); p.v.vel = [0., 0., 21.]; assert!(catches(&p.v, &p.own, &p.c, &p.rig).is_none(), "too fast"); p.v.vel = [0.; 3]; p.c.size = Size { mass: 6000., ..p.c.size }; assert!(catches(&p.v, &p.own, &p.c, &p.rig).is_none(), "too heavy"); p.c = set; (p.c.x, p.c.z) = ([0., 0., -1.], [1., 0., 0.]); assert!(catches(&p.v, &p.own, &p.c, &p.rig).is_none(), "across");
    }
}
