//! How much time passes in the game from one picture to the next. The program begins its pictures a few milliseconds early or late, but the screen shows them at its own even beat: with the measured time the city moved 12 % too far in one picture and too little in the next, which looks like tiny stutters.
/// Only where the screen waits for its beat (macOS, "On" under the page of the screen)
#[derive(Default)] pub struct Pace { /* measured, but not passed in the game yet */ owed: f64, /* how long a picture takes of late, how many beats that is */ mean: f64, stood: f64 }
impl Pace {
    /// took: seconds since the last picture began; beat: how long the screen shows one, 0: not known. A picture so late that it stays longer on the screen also moves further
    pub fn even(&mut self, took: f64, beat: f64) -> f64 {
        if beat <= 0. || took > 0.1 { *self = Pace::default(); return took; }
        self.mean = if self.mean == 0. { took } else { self.mean + (took - self.mean) * 0.15 }; if (self.mean / beat - self.stood).abs() > 0.6 { self.stood = (self.mean / beat).round().max(1.); }
        // one picture is always waiting for the screen, so one that begins a beat early or late is still shown as long as the others
        let whole = self.stood * beat; let off = took + self.owed - whole; if off.abs() > beat * 1.3 { let all = took + self.owed; self.owed = 0.; return all.max(0.); }
        let back = if off.abs() > beat / 2. { 0.2 } else { 0.1 }; self.owed = off * (1. - back); whole + off * back // a part at a time: the screen's beat is never quite what it says
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn pictures_move_evenly() {
        let run = |beat: f64, all: &mut dyn FnMut(usize) -> f64, n: usize| { let mut p = Pace::default(); let (mut real, mut game) = (0., 0.); let mut out = vec![]; for i in 0..n { let t = all(i); real += t; let d = p.even(t, beat); game += d; assert!((real - game).abs() < 0.03, "{i}: the game is {} s behind", real - game); out.push(d); } out };
        let far = |v: &[f64]| { let m = v.iter().sum::<f64>() / v.len() as f64; v.iter().map(|x| (x - m).abs()).fold(0., f64::max) / m }; const B: f64 = 1. / 60.;
        let late = run(B, &mut |i| 2. * B + [0.004, -0.004, 0.0015, -0.0015][i % 4], 2000); assert!(far(&late) < 0.02, "{}", far(&late)); // measured on a Mac mini: 29 to 38 ms, shown every 33.3
        let slow = run(B, &mut |i| 2.004 * B + [0.003, -0.003][i % 2], 5000); assert!(far(&slow) < 0.02, "{}", far(&slow)); // a screen of 59.88 Hz that says 60: no picture now and then twice as long
        let rare = run(B, &mut |i| match i % 50 { 7 => 0.024, 8 => 0.0427, _ => 2. * B }, 2000); assert!(far(&rare) < 0.1, "{}", far(&rare)); // one begins early, the next makes up for it
        let pair = run(B, &mut |i| match i % 50 { 7 => B, 8 => 3. * B, _ => 2. * B }, 2000); assert!(far(&pair) < 0.12, "{}", far(&pair));
        let half = run(B, &mut |i| if i < 100 { 2. * B } else { 3. * B }, 200); assert!((half[150] - 3. * B).abs() < 1e-3 && (half[50] - 2. * B).abs() < 1e-3); for t in run(B, &mut |_| 0.0251, 50) { assert!((0.0..0.05).contains(&t)); } assert_eq!(Pace::default().even(0.021, 0.), 0.021); assert_eq!(Pace::default().even(0.4, B), 0.4);
    }
}
