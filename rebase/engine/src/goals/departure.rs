//! Play the selected garage's camera and hero track over the resident city.
//! The live vehicle stays at spawnPosition until playback hands control back.
use super::*;
use dsf::{cutscene::{Scene, View}, take::Take};
use crate::Pose;

pub struct Gate {
    static_arm: Option<dsf::props::Moved>,
    animated: dsf::props::Set,
    hidden: bool,
}
pub struct Departure { scene: Scene, take: Take, time: f64, noises: Vec<(f64,u32)>, next: usize }
impl Departure {
    pub fn dark(&self) -> f64 { self.scene.dark(self.time) }
    /// The events that have come due since the last time
    fn due(&mut self) -> &[(f64,u32)] {
        let from = self.next;
        self.next = self.noises.partition_point(|n| n.0 <= self.time).max(from);
        &self.noises[from..self.next]
    }
}

impl Game {
    pub fn depart(&mut self, depot: u32, chosen: bool) {
        let Some(name) = self.media.departures.scene(depot,chosen.then_some(self.id)) else { return };
        let scene = match dsf::data::need_game().and_then(|g| Scene::open(&g,name)) {
            Ok(s) => s, Err(e) => { dsf::log::note(&e); return; }
        };
        let Some(hero) = scene.cars().find(|t|t.hero()) else { return };
        let take = scene.drive(&[hero], &self.drive, &self.damage, &*self.world, Take::default());
        if take.all.is_empty() { return; }
        let map = self.city.map();
        let tracks:Vec<_> = scene.things().cloned().collect();
        if let Ok(set) = dsf::data::need_game().and_then(|g|dsf::props::Set::new(&g,&map,&tracks,&mut |_,_|dsf::log::note("missing garage gate"))) {
            if !set.spots().is_empty() {
                self.goals.gate = Some(Gate { static_arm:map.garage_gate(&scene),animated:set,hidden:false });
            }
        }
        self.goals.departure = Some(Departure { noises: scene.noises(), next: 0, scene, take, time: 0. });
        self.screen.cut();
    }

    pub fn move_gate(&mut self, moved: &mut Vec<dsf::props::Moved>) -> Result<(),String> {
        // what a mission took out of the way, also in the pieces of the city that were just read
        let open = self.world.opened();
        if open != self.goals.open || open > 0 && !self.city.fresh.is_empty() {
            if self.goals.doors.is_empty() { self.goals.doors = self.city.map().doors(); }
            moved.extend(self.goals.doors.iter().map(|(kind, m)| dsf::props::Moved { hidden: kind & open > 0, ..*m }));
            self.goals.open = open;
        }
        let Some(gate) = &mut self.goals.gate else { return Ok(()) };
        let time = self.goals.departure.as_ref().map(|d| d.time);
        if gate.hidden != time.is_some() {
            gate.hidden = time.is_some();
            if let Some(arm) = &gate.static_arm {
                moved.push(dsf::props::Moved { hidden:gate.hidden, ..*arm });
            }
        }
        if time.is_none() {
            self.city.bare();
            self.goals.gate = None;
        } else {
            let arms = gate.animated.at(time,&*self.world);
            self.city.furnish(&arms,gate.animated.spots())?;
        }
        Ok(())
    }

    pub fn seek_departure(&mut self, seconds: f64) -> Result<(),String> {
        let exit = self.goals.departure.as_mut().ok_or("no exit scene")?;
        if !(0. ..exit.scene.long).contains(&seconds) { return Err("outside garage exit scene".into()); }
        exit.time = seconds;
        Ok(())
    }
    pub fn end_departure(&mut self) {
        let Some(exit) = self.goals.departure.take() else { return };
        // ended too early with the barrier still moving: its motor must not go on
        if exit.next == 1 { self.play(dsf::sound::garage::GATE[1]); }
        self.goals.air.arrive();
        self.look.reset();
        self.screen.cut();
    }
    /// What the player's car sounds like while the scene drives it
    pub fn exit_motion(&self, car: &mut dsf::sound::Motion) {
        let Some(exit) = &self.goals.departure else { return };
        let m = exit.take.at(exit.time).0;
        (car.at, car.vel, car.ahead) = (exit.take.pos(exit.time), m.vel, m.z);
        (car.speed, car.gas, car.gear) = (dot(m.vel, m.z) as f32, m.pedal[0] as f32, m.gear);
        car.rpm = (m.rpm as f32).max(car.idle);
    }
    pub fn leave_frame(&mut self, dt: f64, pose: &mut Pose) -> Option<View> {
        let exit = self.goals.departure.as_mut()?;
        exit.time += dt;
        if let Some(s) = &self.sound { for n in exit.due() { s.ui(n.1); } }
        let t = exit.time;
        if t >= exit.scene.long {
            self.end_departure();
            return None;
        }
        let (w,h) = self.screen.desk();
        let view = exit.scene.view(t, w as f64 / h.max(1) as f64, &|i| exit.scene.stands(i,t))?;
        let (a,b,k) = exit.take.at(t);
        (pose.pos, pose.x, pose.y, pose.z) = (exit.take.pos(t), norm(ease(a.x,b.x,k)), norm(ease(a.y,b.y,k)), norm(ease(a.z,b.z,k)));
        pose.steer = mix(a.steer,b.steer,k);
        for ((wheel, p), q) in pose.wheels.iter_mut().zip(&a.wheels).zip(&b.wheels) {
            *wheel = [mix(p.up,q.up,k),mix(p.spin,q.spin,k),mix(p.flex,q.flex,k)];
        }
        Some(view)
    }
}
