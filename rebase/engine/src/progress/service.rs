//! Road and Shift proximity in activechallengeshotspotinterface.lua, callbacks
//! 0x7F67B0 / 0x7F6570. The game has a stay timer and a cooldown for each garage.
use super::*;

pub const ENTRY: f64 = 20.;
const COOLDOWN: f64 = 5.; // garagesystem.lua, SetRepairCooldownTime

#[derive(Default)]
pub struct Service {
    elapsed: f64,
    inside: Option<usize>,
    stay: f64,
    since: Vec<f64>,
    pub flash: f64,
}

pub fn nearest(depots: &[Depot], at: V3, radius: f64) -> Option<usize> {
    depots.iter().enumerate().map(|(i,d)| (i, len(sub(d.at, at))))
        .filter(|&(_, r)| r < radius).min_by(|a,b| a.1.total_cmp(&b.1)).map(|(i,_)| i)
}

impl Service {
    /// 0x7F6C40 samples at intervals of at least 0.1 s, ignoring gaps over 0.2.
    /// 0x7F6650 does not test speed. Continuous presence can bypass the cooldown.
    pub fn tick(&mut self, dt: f64, garage: Option<usize>, damage: f64) -> bool {
        self.flash = (self.flash - dt * 4.).max(0.);
        if garage != self.inside { self.inside = garage; self.stay = 0.; }
        self.elapsed += dt;
        if self.elapsed < 0.1 { return false; }
        let step = if self.elapsed > 0.2 { 0. } else { self.elapsed };
        self.elapsed = 0.;
        let mut repair = false;
        if let Some(i) = garage {
            self.stay += step;
            if self.since.len() <= i { self.since.resize(i + 1, COOLDOWN); }
            if (self.since[i] >= COOLDOWN || self.since[i] <= self.stay) && damage > 0. && damage < 1. {
                self.since[i] = 0.;
                self.flash = 1.;
                repair = true;
            }
        }
        for t in &mut self.since { *t += step; }
        repair
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_service_has_two_ranges_and_rejects_wrecks() {
        let d = [Depot { id: 2, at: [0.;3], out: [0.;3], heading: 0., name: String::new(), price: 0 }];
        assert_eq!(nearest(&d, [15.,0.,0.], ENTRY), Some(0));
        assert_eq!(nearest(&d, [15.,0.,0.], INSIDE), None);
        assert_eq!(nearest(&d, [0.,12.,0.], INSIDE), None);
        let mut s = Service::default();
        for damage in [0., 1., 1.2] { assert!(!s.tick(0.1, Some(0), damage)); }
        assert!(!s.tick(0.05, Some(0), 0.8));
        assert!(s.tick(0.05, Some(0), 0.8));
        assert!(s.tick(0.1, Some(0), 0.2));
        s.tick(0.15, None, 0.2);
        assert!(!s.tick(0.1, Some(0), 0.2));
        assert!(s.tick(0.1, Some(1), 0.2));
        for _ in 0..50 { s.tick(0.1, None, 0.2); }
        assert!(s.tick(0.1, Some(0), 0.2));
    }
}
