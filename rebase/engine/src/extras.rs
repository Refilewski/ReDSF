//! The switch "Fuller streets" in the game: dsf::street near the player, hit by cars, and drawn beside the people.
use crate::*; use dsf::{beyond, sea::{self, Bay}, street::{self, Street}};

/// shapes: the number of the first model among `folk`
#[derive(Default)] pub struct Extras { pub street: Street, pub bay: Bay, /* what is drawn of the bay now, by kind */ pub afloat: [usize; 11], pub first: Option<usize> }
impl Game {
    pub fn fuller(&mut self, dt: f64) {
        if !self.beyond.on(beyond::FULLER) || self.studio.is_some() { if self.extras.street.count()[0] > 0 { self.extras.street.clear(); self.extras.bay.clear(); } self.extras.afloat = [0; 11]; return; }
        if self.extras.first.is_none() { let go = || -> Res<Vec<_>> { street::figures()?.into_iter().zip(street::SIZES).chain(sea::figures()?.into_iter().zip(sea::SIZES)).map(|(f, [w, h, l])| { let mut m = dsf::carmodel::Model::person(&f)?; let r = w.max(h).max(l); m.reaches([-r, -r, -r], [r, r, r]); Ok((f, m)) }).collect() }; match go() { Ok(all) => { self.extras.first = Some(self.folk.len()); self.folk.extend(all); } Err(e) => { dsf::log!("fuller streets: {e}"); self.beyond.flip(beyond::FULLER); return; } } }
        let Some(roads) = &self.roads else { return }; let me = self.car.pos; let d = &self.car; let own = { let (l, h) = (d.lo, d.hi); dsf::collision::hull([[l[0], l[2]], [h[0], l[2]], [h[0], h[2]], [l[0], h[2]]].map(|[a, b]| { let p = d.world([a, 0., b]); [p[0], p[2]] }).to_vec()) };
        let mut cars = vec![(me, d.vel, own)]; cars.extend(self.traffic.cars.iter().filter(|c| len(sub(c.pos, me)) < 90. && (c.loose() || c.led)).map(|c| (c.pos, c.vel(), c.hull())));
        let near: Vec<V3> = self.props.spots().iter().map(|s| s.m[3]).filter(|m| (m[0] - me[0]).abs() < 400. && (m[2] - me[2]).abs() < 400.).collect(); let taken = |p: V3| near.iter().any(|m| { let q = sub(*m, p); q[0].abs() < 1.3 && q[2].abs() < 1.3 && q[1].abs() < 3. });
        let hub = self.sight.0; let hits = self.extras.street.step(roads, &*self.world, hub, &taken, &cars, dt); for (at, kind) in hits { let v = len(self.car.vel); self.jolt = self.jolt.max((v / 90.).clamp(0.05, 0.3)); if let Some(s) = &self.sound { s.hit(at, v * 500., true, street::SOUNDS[kind]); } }
    }
}
