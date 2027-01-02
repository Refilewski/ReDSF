//! How much time passes in the game from one picture to the next. The program begins its pictures a few milliseconds early or late, but the screen shows them at its own even beat: with the measured time the city moved 12 % too far in one picture and too little in the next, which looks like tiny stutters.
/// The part of what is owed that is paid back with every picture
const BACK: f64 = 0.02;
/// Only where the screen waits for its beat ("On" under the page of the screen)
#[derive(Default)] pub struct Pace { /* mean of a longer while, see `screen` */ slow: f64, steady: bool, /* measured, but not passed in the game yet */ owed: f64, /* how long a picture takes of late, how many beats that is */ mean: f64, stood: f64, period: f64 }
impl Pace {
    /// A phone can run between two screen rates for a long time (52 pictures on a 120 Hz screen).
    /// Only lend half a beat. Once there, follow the measured pace instead of paying a whole beat back in one jump.
    pub fn phone(&mut self, took: f64, beat: f64) -> f64 {
        if beat <= 0. || took > 0.1 { *self = Self::default(); return took; }
        if self.period != beat { *self = Self { period: beat, mean: took, ..Self::default() }; }
        self.mean += (took - self.mean) * 0.15;
        if (self.mean / beat - self.stood).abs() > 0.6 { self.stood = (self.mean / beat).round().max(1.); }
        let all = took + self.owed;
        self.owed = ((all - self.stood * beat) * 0.9).clamp(-beat * 0.5, beat * 0.5).min(all);
        all - self.owed
    }
    /// Windows and Linux. A screen that waits for the card (G-Sync, FreeSync) shows a picture as long as it took, one with a fixed beat always for whole beats, while the rounds of the program go 9, 24, 9, 24 ms (the log of a GTX 1660 Ti,
    /// 2027-01-01: usual 9.3, a twentieth over 32.8, on average exactly 60 a second). Which of the two it is, the mean of half a second tells: only when it is a whole number of beats is the time made even
    pub fn screen(&mut self, took: f64, beat: f64) -> f64 {
        if beat <= 0. || took > 0.1 { *self = Pace::default(); return took; }
        self.slow = if self.slow == 0. { took } else { self.slow + (took - self.slow) * 0.03 }; let k = self.slow / beat; let off = (k - k.round().max(1.)).abs(); self.steady = off < if self.steady { 0.12 } else { 0.05 };
        if self.steady { self.even(took, beat) } else { let all = took + self.owed; self.owed = 0.; all.max(0.) }
    }
    /// took: seconds since the last picture began; beat: how long the screen shows one, 0: not known. A picture so late that it stays longer on the screen also moves further
    pub fn even(&mut self, took: f64, beat: f64) -> f64 {
        if beat <= 0. || took > 0.1 { *self = Pace::default(); return took; }
        self.mean = if self.mean == 0. { took } else { self.mean + (took - self.mean) * 0.15 }; if (self.mean / beat - self.stood).abs() > 0.6 { self.stood = (self.mean / beat).round().max(1.); }
        // one picture is always waiting for the screen, so one that begins a beat early or late is still shown as long as the others
        let whole = self.stood * beat; let off = took + self.owed - whole; if off.abs() > beat * 1.3 { let all = took + self.owed; self.owed = 0.; return all.max(0.); }
        // A round of 49 ms and soon after one of 22: the queue before the screen takes that up and the pictures still come evenly (measured 2026-12-30 on a Mac mini: 22 of each in 40 s). Paid back within a few pictures, as until then, the city
        // moved up to 10 % too far in them, which is seen when the camera turns fast, in a drift. So it stays owed and goes away so slowly that nobody sees it; that is enough for a screen whose beat is not quite what it says
        self.owed = off * (1. - BACK); whole + off * BACK
    }
}
/// Dynamic resolution: the drawn size goes down while the card needs too long for the wanted pace, and up again when there is room. In steps, because the pictures have to be made anew for each, and slowly up, so that it does not swing
#[derive(Default)] pub struct Ease { step: usize, mean: f64, over: f64, under: f64, /* after a change nothing counts for a moment */ still: f64, since: f64, /* so long it waits before the next try upwards: longer after each that failed */ wait: f64, tried: bool }
const EASE: [f64; 7] = [1., 0.92, 0.84, 0.76, 0.68, 0.6, 0.52];
impl Ease {
    /// card: what the last picture cost the graphics card, took: since the picture before, budget: how long one may take, all in seconds. The answer: how much of the chosen size to draw
    pub fn step(&mut self, card: f64, took: f64, budget: f64) -> f64 {
        if budget <= 0. { *self = Ease::default(); return 1.; } if card <= 0. || took > 0.25 { return EASE[self.step]; } let short = took.min(0.1); self.since += short; if self.wait == 0. { (self.wait, self.still) = (2., 1.); } // the first pictures of a drive are slow for other reasons
        if self.still > 0. { self.still -= short; self.mean = card; return EASE[self.step]; } self.mean += (card - self.mean) * (short * 6.).min(1.); let k = self.mean / budget;
        self.over = if k > 0.95 { self.over + short } else { 0. }; let larger = EASE[self.step.saturating_sub(1)] / EASE[self.step]; self.under = if self.step > 0 && k * larger * larger < 0.85 { self.under + short } else { (self.under - short).max(0.) };
        let to = if self.over > 0.3 && self.step + 1 < EASE.len() {
            if self.tried && self.since < 6. { self.wait = (self.wait * 2.).min(60.); } let want = EASE[self.step] * (0.85 / k).sqrt(); self.tried = false; (self.step + 1..EASE.len()).find(|&i| EASE[i] <= want).unwrap_or(EASE.len() - 1)
        } else if self.under > self.wait { if self.tried && self.since > 20. { self.wait = 2.; } self.tried = true; self.step - 1 } else { return EASE[self.step] };
        (self.step, self.over, self.under, self.still, self.since) = (to, 0., 0., 0.25, 0.); EASE[to]
    }
}
/// How long the pictures of the last while took, for the log: a rate of 60 says nothing about one that took 50 ms
#[derive(Default)] pub struct Tally(Vec<f32>);
impl Tally {
    /// took: seconds
    pub fn add(&mut self, took: f64) { if self.0.len() < 100_000 { self.0.push(took as f32 * 1e3); } }
    /// late: how many took more than half as long again as the usual one. Begins anew
    pub fn text(&mut self) -> String {
        let mut v = std::mem::take(&mut self.0); if v.is_empty() { return "no pictures".into(); } v.sort_by(f32::total_cmp); let at = |k: f32| v[((v.len() - 1) as f32 * k) as usize]; let usual = at(0.5);
        format!("{} pictures, ms: usual {usual:.1}, 95 % under {:.1}, longest {:.1}, late {}", v.len(), at(0.95), at(1.), v.iter().filter(|x| **x > usual * 1.5).count())
    }
}
#[cfg(test)] mod tests { use super::*;
    /// A card that needs `fixed` and `area` times the drawn area [ms]; the answer: sizes at the end of each second
    fn eased(e: &mut Ease, seconds: usize, fixed: f64, area: f64, fps: f64) -> Vec<f64> { let mut k = 1.; let mut out = vec![]; for _ in 0..seconds { let mut t = 0.; while t < 1. { let card = (fixed + area * k * k) / 1e3; let took = card.max(1. / fps); t += took; k = e.step(card, took, 1. / fps); } out.push(k); } out }
    #[test] fn the_drawn_size_follows_the_card() {
        let fast = eased(&mut Ease::default(), 5, 2., 8., 60.); assert!(fast.iter().all(|k| *k == 1.), "{fast:?}");
        let mut e = Ease::default(); let slow = eased(&mut e, 40, 3., 24., 60.); let end = *slow.last().unwrap(); assert!((3. + 24. * end * end) < 16.7 && end >= 0.68, "{slow:?}"); assert!(slow[1] < 1., "{slow:?}");
        assert!(slow[5..].windows(2).filter(|w| w[0] != w[1]).count() < 4, "it swings: {slow:?}");
        let free = eased(&mut e, 90, 2., 8., 60.); assert_eq!(*free.last().unwrap(), 1., "{free:?}"); assert_eq!(*eased(&mut Ease::default(), 5, 60., 60., 60.).last().unwrap(), 0.52);
        assert_eq!(e.step(0.1, 0.1, 0.), 1.); let mut e = Ease::default(); for i in 0..100 { assert_eq!(e.step(if i == 50 { 0.08 } else { 0.012 }, 0.0167, 1. / 60.), 1., "one slow picture"); }
    }
    #[test] fn phones_keep_time_when_the_screen_changes() {
        let mut p = Pace::default();
        for hz in [60., 90., 120., 60.] {
            let beat = 1. / hz;
            let mut debt: f64 = 0.;
            for i in 0..240 {
                let took = beat + if i % 2 == 0 { 0.002 } else { -0.002 };
                let dt = p.phone(took, beat); debt += took - dt;
                assert!((dt - beat).abs() < 0.0003 && debt.abs() <= beat * 0.5);
            }
        }
        let beat = 1. / 120.; let mut debt: f64 = 0.;
        for i in 0..1000 {
            let took = 1. / 52.; let dt = p.phone(took, beat); debt += took - dt;
            assert!(debt.abs() <= beat * 0.5 + 1e-10);
            if i > 5 { assert!((dt - took).abs() < 1e-9); }
        }
        assert_eq!(p.phone(0.35, beat), 0.35); assert_eq!(p.phone(0.018, 0.), 0.018);
    }
    #[test] fn a_late_picture_is_counted() { let mut t = Tally::default(); for i in 0..100 { t.add(if i % 25 == 7 { 0.05 } else { 0.0167 }); } assert_eq!(t.text(), "100 pictures, ms: usual 16.7, 95 % under 16.7, longest 50.0, late 4"); assert_eq!(t.text(), "no pictures"); }
    #[test] fn short_and_long_rounds_move_evenly_on_a_fixed_screen() {
        let run = |beat: f64, all: &dyn Fn(usize) -> f64| { let mut p = Pace::default(); let (mut real, mut game, mut worst) = (0., 0., 0f64); for i in 0..3000 { let t = all(i); real += t; let d = p.screen(t, beat); game += d; assert!((real - game).abs() < 0.04, "{i}: {} s behind", real - game); if i > 300 { worst = worst.max((d - beat).abs() / beat); } } worst };
        assert!(run(1. / 60., &|i| if i % 2 == 0 { 0.0093 } else { 0.02403 }) < 0.06); // without it: 44 %
        let mut p = Pace::default(); for i in 0..600 { let t = 0.0125 + 0.0008 * (i as f64 * 0.37).sin(); let d = p.screen(t, 1. / 144.); if i > 100 { assert!((d - t).abs() < 1e-9); } } // G-Sync at 80 pictures on a screen of 144: as it took
        assert_eq!(Pace::default().screen(0.021, 0.), 0.021);
    }
    #[test] fn pictures_move_evenly() {
        let run = |beat: f64, all: &mut dyn FnMut(usize) -> f64, n: usize| { let mut p = Pace::default(); let (mut real, mut game) = (0., 0.); let mut out = vec![]; for i in 0..n { let t = all(i); real += t; let d = p.even(t, beat); game += d; assert!((real - game).abs() < 0.03, "{i}: the game is {} s behind", real - game); out.push(d); } out };
        let far = |v: &[f64]| { let m = v.iter().sum::<f64>() / v.len() as f64; v.iter().map(|x| (x - m).abs()).fold(0., f64::max) / m }; const B: f64 = 1. / 60.;
        let late = run(B, &mut |i| 2. * B + [0.004, -0.004, 0.0015, -0.0015][i % 4], 2000); assert!(far(&late) < 0.02, "{}", far(&late)); // measured on a Mac mini: 29 to 38 ms, shown every 33.3
        let slow = run(B, &mut |i| 2.004 * B + [0.003, -0.003][i % 2], 5000); assert!(far(&slow) < 0.02, "{}", far(&slow)); // a screen of 59.88 Hz that says 60: no picture now and then twice as long
        let rare = run(B, &mut |i| match i % 50 { 7 => 0.024, 8 => 0.0427, _ => 2. * B }, 2000); assert!(far(&rare) < 0.1, "{}", far(&rare)); // one begins early, the next makes up for it
        let pair = run(B, &mut |i| match i % 50 { 7 => B, 8 => 3. * B, _ => 2. * B }, 2000); assert!(far(&pair) < 0.12, "{}", far(&pair));
        let queue = run(B, &mut |i| match i % 40 { 7 => 0.0491, 8 | 9 => 2. * B, 10 => 0.0208, 11 => 0.0301, 12 => 0.0333, _ => 2. * B }, 2000); assert!(far(&queue) < 0.015, "{}", far(&queue)); // the rounds of a drift on a Mac mini, while the screen showed every picture for 33.3 ms
        let half = run(B, &mut |i| if i < 100 { 2. * B } else { 3. * B }, 200); assert!((half[150] - 3. * B).abs() < 1e-3 && (half[50] - 2. * B).abs() < 1e-3); for t in run(B, &mut |_| 0.0251, 50) { assert!((0.0..0.05).contains(&t)); } assert_eq!(Pace::default().even(0.021, 0.), 0.021); assert_eq!(Pace::default().even(0.4, B), 0.4);
    }
}
