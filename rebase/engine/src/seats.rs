//! SDL keeps an instance ID until unplug. Never promote the remaining
//! controller into the empty seat or route a combined trigger to both cars.
use crate::*;
use dsf::pad::{Edges, Levels};

#[derive(Default)]
pub struct Seats {
    pub two: bool,
    ids: [Option<u32>; 2],
    edges: [Edges; 2],
    second: Held,
    change: bool,
    time: f64,
}

impl Seats {
    fn assign(&mut self, pads: impl Iterator<Item = (u32, Levels)> + Clone) -> [Levels; 2] {
        let start = usize::from(!self.two);
        for id in &mut self.ids {
            if id.is_some_and(|k| !pads.clone().any(|(i, _)| k == i)) { *id = None; }
        }
        let mut out = [[0.; controls::LEVELS]; 2];
        for (i, sample) in pads {
            let at = self.ids.iter().position(|id| *id == Some(i))
                .or_else(|| (start..2).find(|&k| self.ids[k].is_none()));
            if let Some(k) = at {
                self.ids[k] = Some(i);
                out[k] = sample;
            }
        }
        out
    }
}

pub fn drive(c: &Controls, keys: &Held) -> Input {
    Input { gas: c.much(Action::Gas, keys), brake: c.much(Action::Brake, keys),
        steer: c.steer(keys)[0], hand: c.on(Action::Hand, keys),
        boost: c.on(Action::Boost, keys), ram: c.on(Action::Ram, keys) }
}

impl Game {
    pub fn route_pads(&mut self, keys: &mut Held, pads: impl Iterator<Item = (u32, Levels)> + Clone) -> Vec<Event> {
        let Some(l) = &mut self.local else { return vec![] };
        let s = &mut l.seats;
        let [first, second] = s.assign(pads);
        keys.pad = first;
        s.second.pad = second;
        let mut events = s.edges[0].step(&first, s.time);
        for event in s.edges[1].step(&second, s.time) {
            match event {
                Event::Down(k) => {
                    s.second.insert(k);
                    if self.controls.is(Action::View, k) { s.change = true; }
                    if self.controls.is(Action::Pause, k) { events.push(Event::Down(key::ESC)); }
                }
                Event::Up(k) => { s.second.remove(&k); }
                _ => {}
            }
        }
        events
    }

    pub fn partner_controls(&mut self, dt: f64) {
        let Some(l) = &mut self.local else { return };
        let s = &mut l.seats;
        s.time += dt;
        let change = std::mem::take(&mut s.change);
        let held = std::mem::take(&mut s.second);
        l.input = drive(&self.controls, &held);
        let d = &mut l.driver;
        d.car.pad = self.controls.steer(&held)[1];
        d.toast.1 -= dt;
        if change {
            d.camera = match d.camera { 0 | 1 => d.camera + 1, 2 if d.seat.is_some() => 3, _ => 0 };
            l.views.screen.cut();
        }
        let map = self.controls.on(Action::Map, &held);
        l.views.hud.opens = map;
        l.views.hud.open = clamp(l.views.hud.open + if map { dt } else { -dt } * 4., 0., 1.);
        // The stick can cut the camera. Keep that cut on the right screen.
        self.exchange();
        if let Some(l) = &mut self.local { std::mem::swap(&mut self.screen, &mut l.views.screen); }
        self.glance(&held, dt);
        if let Some(l) = &mut self.local { std::mem::swap(&mut self.screen, &mut l.views.screen); }
        self.exchange();
        if let Some(l) = &mut self.local { l.seats.second = held; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pad(id: u32, gas: f64) -> (u32, Levels) {
        let mut v = [0.; controls::LEVELS];
        v[controls::RT] = gas;
        (id, v)
    }
    #[test]
    fn exclusive_even_after_unplug() {
        let samples = [pad(41, 0.6), pad(93, 1.)];
        let mut seats = Seats::default();
        let gas = |v: [Levels; 2]| v.map(|l| l[controls::RT]);
        assert_eq!(gas(seats.assign(samples.into_iter())), [0., 0.6]);
        let mut seats = Seats { two: true, ..Default::default() };
        assert_eq!(gas(seats.assign(samples.into_iter())), [0.6, 1.]);
        assert_eq!(gas(seats.assign([samples[1]].into_iter())), [0., 1.]);
        assert_eq!(gas(seats.assign([samples[1], pad(95, 0.4)].into_iter())), [0.4, 1.]);
        assert_eq!(gas(seats.assign(std::iter::empty())), [0., 0.]);
    }
}
