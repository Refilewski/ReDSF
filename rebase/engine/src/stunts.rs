//! Money (the game's willpower) for driving well in the open city: drifts, jumps, overtaking, near misses, the boost, turns and rolls. Nothing is paid for what is knocked over: the missions do that.
//! The limits, the sums and the order are the game's (`Driver.exe`, the addresses at each of them; `../code/names.txt`), read from its code, not measured in the running game. It looks 30 times a second, and so do we.
use crate::{math::*, traffic::Other, vehicle::Vehicle};
use std::{collections::HashMap, f64::consts::PI};
pub const BEAT: f64 = 1. / 30.;
/// What is said, by the number of the game's own text
pub const DRIFT: u32 = 182722; pub const JUMP: u32 = 182723; pub const BONUS: u32 = 245876; pub const OVERTAKE: u32 = 243918; pub const CLOSE: u32 = 243922; pub const BOOST: u32 = 243917; pub const REVERSE: u32 = 245388; pub const HALF: u32 = 245387; pub const ROUND: u32 = 245389; pub const ROLL: u32 = 245390; pub const HOP: u32 = 243920; pub const TOKEN: u32 = 245880; pub const DARE: u32 = 245877; pub const UNDER: u32 = 243921;
pub const TEXTS: [u32; 14] = [DARE, DRIFT, JUMP, BONUS, OVERTAKE, CLOSE, BOOST, REVERSE, HALF, ROUND, ROLL, HOP, TOKEN, UNDER];
/// Extra money for a long drift or jump, for every 50 m (0xE2BDD0, 0xE2BC90)
const EXTRA: [u32; 6] = [0, 0, 100, 150, 250, 500]; fn extra(far: f64) -> u32 { EXTRA[((far / 50.) as usize).min(5)] }
/// A line in the corner. metres: it counts them, otherwise money; left: seconds after its end, None: it still grows
#[derive(Clone, Debug, PartialEq)] pub struct Line { pub text: u32, pub n: u32, pub metres: bool, pub left: Option<f64> }
/// What the sound has to do: the counter begins and ends, a car was passed for money, and which car was passed at all
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Heard { Count, Stop, Passed, Beside(u64) }
/// Events for the game's scoring callbacks. They are produced even with the sound off.
#[derive(Clone, Copy, Debug)]
pub enum Feat {
    Pass { speed: f64, same_way: bool, aside: f64 },
    Over { model: usize },
    Roll { radians: f64, wheels: usize },
    /// Under a trailer now, and no longer. lead: who pulls it
    Under { lead: u64 }, Out,
}
#[derive(Default)] pub struct Stunts {
    feats: Vec<Feat>, /* since the last step, from `under` */ news: Vec<Feat>, /* the trailer it is under, and was that paid */ below: Option<(u64, bool)>,
    pub lines: Vec<Line>, owed: u32, earned: u32, rest: f64, /* no money for so long after a crash */ shut: f64, was: Option<V3>, head: f64, drift: Option<f64>, jump: Option<V3>, boost: (f64, f64),
    /* which side of the car the others were on; metres above those flown over */ side: HashMap<u64, bool>, over: Vec<u64>, passed: [(u32, f64); 2],
    /* reversing: how far it has turned since, steps of driving away */ back: Option<(f64, f64)>, /* sliding: how far it has turned, steps with grip */ spin: Option<(f64, u32)>, /* in the air: how far it has rolled, how long, the sideways axis before */ roll: (f64, u32),
}
/// Degrees between where the car points and where it goes, on the ground
fn aslant(c: &Vehicle) -> f64 { let v = [c.vel[0], c.vel[2]]; let z = [c.z[0], c.z[2]]; let l = v[0].hypot(v[1]) * z[0].hypot(z[1]); if l < 1e-6 { 0. } else { clamp((v[0] * z[0] + v[1] * z[1]) / l, -1., 1.).acos().to_degrees() } }
impl Stunts {
    /// The car was put elsewhere or changed: what is running counts no more
    pub fn forget(&mut self) { *self = Stunts { owed: self.owed, earned: self.earned, below: self.below, news: std::mem::take(&mut self.news), ..Stunts::default() }; }
    /// Under a trailer (0x8D1E30, 0x78D3E0), in every step of the physics: who pulls it, and is the car through to its middle. Once each time, 100
    pub fn under(&mut self, now: Option<(u64, bool)>) {
        let Some((lead, through)) = now else { if self.below.take().is_some() { self.news.push(Feat::Out); } return }; if self.below.map(|b| b.0) != Some(lead) { self.below = Some((lead, false)); self.news.push(Feat::Under { lead }); } if through && self.below == Some((lead, false)) { self.below = Some((lead, true)); let before = self.owed; self.once(UNDER, 100); self.earned += self.owed - before; }
    }
    /// A hard blow: a second without money (its scripts: from "dent" on, 7500 N·s, the whole impulse of the contact)
    pub fn crash(&mut self, push: f64) { if push >= 7500. { self.shut = 1.; } }
    /// Money that is counted elsewhere: only its line
    pub fn tell(&mut self, text: u32, n: u32) { self.lines.push(Line { text, n, metres: false, left: Some(2.5) }); }
    /// Money earned since the last look
    pub fn paid(&mut self) -> u32 { std::mem::take(&mut self.owed) }
    /// Earnings since the last physics step polled by a mission. Independent of when the purse is updated.
    pub fn earned(&mut self) -> u32 { std::mem::take(&mut self.earned) }
    pub fn feats(&mut self) -> Vec<Feat> { std::mem::take(&mut self.feats) }
    fn line(&mut self, text: u32, n: u32, metres: bool) { match self.lines.iter_mut().find(|l| l.text == text && l.left.is_none()) { Some(l) => l.n = n, None => self.lines.push(Line { text, n, metres, left: None }) } }
    fn end(&mut self, text: u32) { for l in self.lines.iter_mut().filter(|l| l.text == text && l.left.is_none()) { l.left = Some(2.); } }
    fn once(&mut self, text: u32, n: u32) { self.owed += n; self.lines.push(Line { text, n, metres: false, left: Some(2.5) }); }
    /// How far the drift and the jump that run now have gone, in metres. For the missions
    pub fn running(&self, at: V3) -> [Option<f64>; 2] { [self.drift, self.jump.map(|from| len(sub(at, from)))] }
    /// A drift or a jump is over: a point for each metre, and more for a long one
    fn long(&mut self, text: u32, far: f64, out: &mut Vec<Heard>) { if far <= 1. { self.lines.retain(|l| l.text != text || l.left.is_some()); } else { self.end(text); self.owed += far as u32; let more = extra(far); if more > 0 { self.once(BONUS, more); } out.push(Heard::Stop); } }
    /// Time goes on
    pub fn step(&mut self, c: &Vehicle, others: &[Other], boost: bool, dt: f64) -> Vec<Heard> { let mut out = vec![]; self.feats = std::mem::take(&mut self.news); self.rest += dt; while self.rest >= BEAT { self.rest -= BEAT; let before = self.owed; self.beat(c, others, boost, &mut out); self.earned += self.owed - before; } out }
    fn beat(&mut self, c: &Vehicle, others: &[Other], boost: bool, out: &mut Vec<Heard>) {
        for l in &mut self.lines { if let Some(t) = &mut l.left { *t -= BEAT; } } self.lines.retain(|l| l.left.is_none_or(|t| t > 0.));
        let head = c.z[0].atan2(c.z[2]); let turned = wrap(head - self.head); self.head = head; let was = self.was.replace(c.pos); let went = was.map_or(0., |w| len(sub(c.pos, w)));
        if went > len(c.vel) * BEAT + 3. { let keep = self.was; self.forget(); (self.was, self.head) = (keep, head); return; }
        self.shut -= BEAT; if self.shut > 0. { if let Some(d) = self.drift.take() { self.long(DRIFT, d, out); } if self.jump.take().is_some() { self.lines.retain(|l| l.text != JUMP || l.left.is_some()); out.push(Heard::Stop); } if self.boost.0 > 0. { self.boost = (0., 0.); self.end(BOOST); } (self.back, self.spin, self.roll) = (None, None, (0., 0)); self.side.clear(); return; }
        let fast = len(c.vel); let ahead = dot(c.vel, c.z); let slant = aslant(c);
        // a drift: 0x788740
        match self.drift {
            None => if c.down > 0 && fast > 13. && slant > 10. && slant <= 90. { self.drift = Some(0.); },
            Some(d) => if c.down == 0 || fast < 8.9 || !(7. ..=90.).contains(&slant) { self.drift = None; self.long(DRIFT, d, out); } else { let now = d + went; self.drift = Some(now); if now > 1. { if d <= 1. { out.push(Heard::Count); } self.line(DRIFT, now as u32, true); } }
        }
        // a jump, in a straight line from where it took off: 0x787DC0, 0x787BD0
        match self.jump {
            None => if c.down == 0 && c.y[1] > 0.5 { self.jump = Some(was.unwrap_or(c.pos)); },
            Some(from) => { let far = len(sub(c.pos, from)); if c.down > 0 { self.jump = None; self.long(JUMP, far, out); } else if far > 1. { if !self.lines.iter().any(|l| l.text == JUMP && l.left.is_none()) { out.push(Heard::Count); } self.line(JUMP, far as u32, true); } }
        }
        // the boost, after 1.5 s of it a point for each metre: 0x78D6C0
        if boost { self.boost.0 += BEAT; if self.boost.0 >= 1.5 { self.boost.1 += went; if self.boost.1 >= 1. { self.line(BOOST, self.boost.1 as u32, false); } } } else if self.boost.0 > 0. { self.owed += self.boost.1 as u32; self.boost = (0., 0.); self.end(BOOST); }
        // reversing, a turn by more than 90 degrees, and away: 0x78C410
        if ahead < -6.7 { let t = self.back.map_or(0., |b| b.0); self.back = Some((if t * turned < 0. && t.abs() < 0.3 { turned } else { t + turned }, 0.)); }
        else if let Some((t, n)) = self.back { if c.down == 0 || fast < 1. && t.abs() < 0.8 { self.back = None; } else if t.abs() > PI / 2. && ahead > 6.7 && slant < 45. { let n = n + 1. + if slant.to_radians().cos() > 0.99 { 3. } else { 0. }; if n >= 50. { self.back = None; self.once(REVERSE, 50); } else { self.back = Some((t, n)); } } else { self.back = Some((t + turned, n)); } }
        // round on sliding rear wheels: 0x78CB60
        let loose = c.down > 0 && fast > 3. && c.wheels.iter().any(|w| !w.front && w.touch && (w.slip.abs() > 0.2 || dot(w.vel.unwrap_or(c.vel), w.side).abs() > 2.));
        match self.spin {
            None => if loose && ahead > 3. && self.back.is_none() { self.spin = Some((turned, 0)); },
            Some((t, n)) => { let t = if t * turned < 0. && turned.abs() > 0.01 { turned } else { t + turned }; let n = if loose { 0 } else { n + 1 }; if n < 3 { self.spin = Some((t, n)); } else { self.spin = None; if t.abs() > 5.969 { self.once(ROUND, 100); } else if t.abs() > 2.8274 { self.once(HALF, 50); } } }
        }
        // over its own side in the air: 0x78CFB0
        if c.down == 0 { self.roll = (self.roll.0 + dot(c.ang, c.z) * BEAT, self.roll.1 + 1); } else if c.down >= 3 { let (t, n) = std::mem::take(&mut self.roll); if n > 3 && t.abs() > 3.927 { self.feats.push(Feat::Roll { radians: t, wheels: c.down }); self.once(ROLL, 500); } } else if c.y[1] < 0.2 { self.roll = (0., 0); }
        self.pass(c, others, out);
    }
    /// Another car: passed (0x78A830) or flown over (0x7896F0)
    fn pass(&mut self, c: &Vehicle, others: &[Other], out: &mut Vec<Heard>) {
        let near: Vec<&Other> = others.iter().filter(|o| len(sub(o.pos, c.pos)) < 20.).collect(); self.side.retain(|id, _| near.iter().any(|o| o.id == *id));
        for o in &near {
            let d = sub(c.pos, o.pos); let along = if dot(o.z, c.z) < 0. { -1. } else { 1. }; let now = dot(d, o.z) * along > 0.; let was = self.side.insert(o.id, now); let (aside, up) = (dot(d, o.x).abs(), d[1]);
            if c.down == 0 && up > (o.size.hi[1] - o.size.lo[1]) * 0.6 && aside < o.size.hi[0] && dot(d, o.z).abs() < o.size.hi[2] && !self.over.contains(&o.id) { self.over.push(o.id); self.feats.push(Feat::Over { model: o.model }); }
            if was != Some(false) || !now || c.down == 0 { continue; } let wide = o.size.hi[0] + c.hi[0]; if dot(o.z, c.z).abs() <= 0.707 || aside < wide || aside > 5. && along > 0. || dot(c.vel, c.z) < 1. { continue; }
            let (k, much, more) = if along > 0. { (0, 5, dot(sub(c.vel, o.vel()), c.z)) } else { (1, 10, f64::MAX) }; if more < 20. / 2.23694 { continue; } if !o.led { out.push(Heard::Beside(o.id)); } if aside > 5. { continue; }
            self.feats.push(Feat::Pass { speed: dot(o.vel(), o.z), same_way: along > 0., aside });
            self.passed[k].0 += much; self.passed[k].1 = 3.; let n = self.passed[k].0; self.line([OVERTAKE, CLOSE][k], n, false); out.push(Heard::Passed);
        }
        for k in 0..2 { if self.passed[k].0 > 0 { self.passed[k].1 -= BEAT; if self.passed[k].1 <= 0. { self.owed += std::mem::take(&mut self.passed[k]).0; self.end([OVERTAKE, CLOSE][k]); } } }
        if c.down >= 3 && !self.over.is_empty() { let n = std::mem::take(&mut self.over).into_iter().filter(|id| others.iter().find(|o| o.id == *id).is_none_or(|o| { let d = sub(c.pos, o.pos); d[1] < 0.6 * (o.size.hi[1] - o.size.lo[1]) + 0.3 })).count(); for _ in 0..n { self.once(HOP, 100); } }
    }
}

#[cfg(test)] mod tests { use super::*; use crate::{collision::*, vehicle::Input};
    struct Flat; impl Land for Flat { fn ground(&self, _: f64, _: f64, _: f64) -> Option<Surface> { Some(Surface { h: 0., n: [0., 1., 0.], kind: 5 }) } fn known(&self, _: f64, _: f64) -> bool { true } fn wall(&self, _: f64, _: f64, _: f64) -> Option<Wall> { None } fn solids(&self, _: f64, _: f64, _: f64) -> Vec<&Solid> { vec![] } }
    fn car() -> Option<Vehicle> { let dir = crate::data::need_game().ok()?; let d = crate::data::garage(&dir).unwrap().load(62, 0).unwrap().drive; let mut c = Vehicle::new(&d, &Flat); c.place(&Flat, [0.; 3], 0.); for _ in 0..60 { c.step(&Flat, Input::default()); } Some(c) }
    /// Moves the car as told, without its physics: angle between nose and way in degrees, speed, seconds
    fn slide(s: &mut Stunts, c: &mut Vehicle, slant: f64, fast: f64, secs: f64) -> Vec<Heard> { let a = slant.to_radians(); (c.z, c.x) = ([a.sin(), 0., a.cos()], [a.cos(), 0., -a.sin()]); c.vel = [0., 0., fast]; let mut out = vec![]; for _ in 0..(secs / BEAT).round() as usize { c.pos[2] += fast * BEAT; out.extend(s.step(c, &[], false, BEAT + 1e-9)); } out }
    #[test] fn a_drift_and_a_jump_pay_by_the_metre() {
        assert_eq!([0., 49., 99.9, 100., 151., 200., 260., 900.].map(extra), [0, 0, 0, 100, 150, 250, 500, 500]);
        let Some(mut c) = car() else { return }; let mut s = Stunts::default(); slide(&mut s, &mut c, 0., 20., 1.); assert!(s.lines.is_empty() && s.paid() == 0);
        let h = slide(&mut s, &mut c, 30., 20., 6.); assert_eq!(h, [Heard::Count]); assert!((117..=120).contains(&s.lines[0].n) && s.lines[0].metres); assert_eq!(s.paid(), 0); assert_eq!(slide(&mut s, &mut c, 0., 20., 0.2), [Heard::Stop]); let p = s.paid(); assert!((217..=220).contains(&p), "{p}"); assert_eq!(s.lines.len(), 2);
        slide(&mut s, &mut c, 0., 20., 3.); assert!(s.lines.is_empty()); slide(&mut s, &mut c, 30., 12., 2.); assert!(s.lines.is_empty(), "too slow");
        c.down = 0; slide(&mut s, &mut c, 0., 20., 1.); c.down = 4; slide(&mut s, &mut c, 0., 20., 0.1); let p = s.paid(); assert!((19..=22).contains(&p), "{p}");
        c.pos[0] += 500.; c.down = 0; slide(&mut s, &mut c, 0., 20., 0.1); assert_eq!(s.paid(), 0); // put elsewhere
        c.down = 4; slide(&mut s, &mut c, 30., 20., 1.); s.crash(9000.); slide(&mut s, &mut c, 30., 20., 0.9); let p = s.paid(); assert!(p < 22 && s.drift.is_none(), "{p}");
    }
    /// Turns the nose by so many degrees in so many seconds while the car goes on its way
    fn turn(s: &mut Stunts, c: &mut Vehicle, from: f64, by: f64, vel: V3, secs: f64) { let n = (secs / BEAT).round() as usize; for i in 1..=n { let a = (from + by * i as f64 / n as f64).to_radians(); (c.z, c.x) = ([a.sin(), 0., a.cos()], [a.cos(), 0., -a.sin()]); c.vel = vel; c.pos = add(c.pos, vel, BEAT); s.step(c, &[], false, BEAT + 1e-9); } }
    #[test] fn turns_and_rolls() {
        let Some(mut c) = car() else { return }; let grip = |c: &mut Vehicle, on: bool| for w in &mut c.wheels { w.slip = if on { 0. } else { 0.5 }; w.vel = Some([0.; 3]); w.touch = true; };
        for (by, pay) in [(120., 0), (180., 50), (-360., 100)] { let mut s = Stunts::default(); grip(&mut c, true); turn(&mut s, &mut c, 0., 0., [0., 0., 12.], 0.5); grip(&mut c, false); turn(&mut s, &mut c, 0., by, [0., 0., 12.], 1.2); grip(&mut c, true); turn(&mut s, &mut c, by, 0., [0., 0., 12.], 0.3); let all: u32 = s.lines.iter().filter(|l| [HALF, ROUND].contains(&l.text)).map(|l| l.n).sum(); assert_eq!(all, pay, "{by}"); }
        let mut s = Stunts::default(); grip(&mut c, true); turn(&mut s, &mut c, 0., 0., [0., 0., -10.], 1.); turn(&mut s, &mut c, 0., 180., [0., 0., -10.], 1.); turn(&mut s, &mut c, 180., 0., [0., 0., -10.], 2.5); assert_eq!(s.lines.iter().filter(|l| l.text == REVERSE).count(), 1); assert_eq!(s.lines.iter().filter(|l| l.text == HALF).count(), 0);
        let mut s = Stunts::default(); turn(&mut s, &mut c, 0., 0., [0., 0., 15.], 0.2); (c.down, c.ang) = (0, [0., 0., 6.]); turn(&mut s, &mut c, 0., 0., [0., 0., 15.], 1.); (c.down, c.ang) = (4, [0.; 3]); turn(&mut s, &mut c, 0., 0., [0., 0., 15.], 0.2); assert!(s.lines.iter().any(|l| l.text == ROLL && l.n == 500));
    }
    #[test] fn under_a_trailer_pays_once() {
        let mut s = Stunts::default(); for through in [false, true, true] { s.under(Some((7, through))); } assert_eq!((s.paid(), s.news.len()), (100, 1)); s.under(None); s.under(None); s.under(Some((7, true))); assert_eq!((s.paid(), s.news.len()), (100, 3)); s.under(Some((8, false))); assert_eq!((s.paid(), s.news.len()), (0, 4));
    }
    #[test] fn others_passed() {
        let Some(mut c) = car() else { return }; let d = crate::data::garage(&crate::data::need_game().unwrap()).unwrap().load(62, 0).unwrap().drive;
        let other = |id: u64, x: f64, z: f64, dir: f64, fast: f64| Other::stands(id, [x, 0., z], dir, fast, crate::traffic::size(&d));
        let mut go = |all: Vec<Other>, secs: f64| { let mut s = Stunts::default(); let mut all = all; c.pos = [0.; 3]; (c.z, c.x, c.down) = ([0., 0., 1.], [1., 0., 0.], 4); c.vel = [0., 0., 25.]; for _ in 0..(secs / BEAT) as usize { c.pos[2] += 25. * BEAT; for o in &mut all { *o = o.later(BEAT); } s.step(&c, &all, false, BEAT + 1e-9); } s.paid() };
        assert_eq!(go(vec![other(1, 3., 30., 1., 10.)], 8.), 5); assert_eq!(go(vec![other(1, 3., 30., 1., 20.)], 9.), 0, "not fast enough"); assert_eq!(go(vec![other(1, 3., 60., -1., 10.)], 8.), 10); assert_eq!(go(vec![other(1, 3., 60., -1., 10.), other(2, -3., 80., -1., 10.)], 8.), 20); assert_eq!(go(vec![other(1, 9., 30., 1., 10.)], 8.), 0, "too far aside");
    }
}
