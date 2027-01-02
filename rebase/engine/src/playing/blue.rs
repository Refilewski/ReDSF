//! Blue activities in free play. Focus opens the installed preview.
//! A trial owns its VM from the question through the result and retry.
use super::{events::Event, *};
use dsf::{
    collision::Land,
    hud::{preview::Pick, ActivityMarkers},
    map::hotspot::Disc,
    missions::{
        activities::{self, Place},
        trial::Trial,
    },
};

pub(super) struct City {
    places: Vec<Place>,
    art: ActivityMarkers,
}

impl City {
    pub(super) fn read(game: &std::path::Path, scripts: &mut Missions) -> Res<Self> {
        Ok(Self {
            places: scripts.activities()?,
            art: ActivityMarkers::open(game)?,
        })
    }
}

pub(super) struct Attempt {
    pub trial: Trial,
    pub place: Place,
    pub preview: Option<(f64, bool)>,
    pub above: Option<V3>,
    pub camera: usize,
}

impl Game {
    fn blue_city(&self) -> Option<&City> {
        // split screen has no activities, dares and missions
        if self.local.is_some()
            || self.in_mission()
            || self.dare_ends()
            || self.previews()
            || self.goals.departure.is_some()
            || self.studio.is_some()
            || self.photo.is_some()
            || self.fly.is_some()
            || self.damage.total >= 1.
            || self.police.chase
        {
            return None;
        }
        self.playing.city.as_ref()
    }
    /// For scripts of play.rs: to the sign with this number in the list
    pub fn to_sign(&mut self, number: usize) -> Res<()> {
        let all = self.playing.city.as_ref().map(|c| &c.places[..]).unwrap_or_default();
        let p = *number.checked_sub(1).and_then(|n| all.get(n)).ok_or("sign: no such number")?;
        self.put(p.at, p.heading.to_degrees())?;
        self.know();
        Ok(())
    }
    fn near_activity(&self) -> Option<Place> {
        let city = self.blue_city()?;
        if self.above.as_ref().is_some_and(|a| !a.shift.still()) || self.garage_target().is_some() {
            return None;
        }
        activities::nearest(&city.places, self.around())
    }
    pub(super) fn blue_lights(&self, (eye, at, fov): (V3, V3, f64), depth: Option<u32>) {
        let Some(city) = self.blue_city() else { return };
        let all = activities::shown(&city.places, &self.goals.got.activities, eye, sub(at, eye));
        if all.is_empty() {
            return;
        }
        let (w, h) = self.screen.desk();
        let cam = tilted(
            eye,
            at,
            fov.to_radians(),
            w as f64 / h as f64,
            dsf::render::NEAR,
            if self.eyes.is_some() {
                0.
            } else {
                self.screen.roll
            },
        );
        let under: Vec<_> = all
            .iter()
            .filter(|s| s.gadget == 270)
            .map(|s| Disc::dare(s.at))
            .collect();
        self.hud.discs(&under, &cam, depth, &|x, z, top| {
            self.world.ground(x, z, top).map(|g| g.h)
        });
        self.hud.activity_signs(&city.art, &all, &cam, depth);
    }
    pub(super) fn blue_map(&mut self) {
        let Some(city) = self.blue_city() else { return };
        let marks: Vec<_> = city
            .places
            .iter()
            .map(|p| {
                city.art
                    .mark(p.at, self.goals.got.activities.contains(&p.network))
            })
            .collect();
        self.hud.marks.extend(marks);
    }
    pub fn blue_prompt(&mut self, dt: f64) -> bool {
        if let Some(Event::Checkpoint(a)) = &mut self.playing.event {
            self.hud.garage_prompt(None, false, "");
            if let Some((time, no)) = &mut a.preview {
                *time += dt;
                let pick = if *time < 1.5 {
                    Pick::None
                } else {
                    Pick::Two(*no)
                };
                let place = a.place;
                self.hud
                    .activity_card(&place, pick, self.controls.accept(), |id| {
                        self.playing.word(id)
                    });
            } else {
                self.hud.preview(None, false);
            }
            return true;
        }
        let Some(place) = self.near_activity() else {
            return false;
        };
        let key = self.controls.name(Action::Hint);
        if self.above.is_some() {
            self.hud.garage_prompt(None, false, "");
            self.hud
                .activity_card(&place, Pick::One, key, |id| self.playing.word(id));
        } else {
            self.hud.preview(None, false);
            self.hud.garage_prompt(None, true, &key);
            self.hud.dare_prompt(
                &self.playing.word(245788),
                &self.playing.word(dsf::missions::places::LOOK),
                &key,
            );
        }
        true
    }
    pub(super) fn focus_blue(&mut self) -> bool {
        let Some(place) = self.near_activity() else {
            return false;
        };
        let opened = (|| -> Res<()> {
            let miles = self.playing.word(183840).to_lowercase().contains("mph");
            let trial = Trial::on_map(
                &data::need_game()?,
                self.world.clone(),
                miles,
                place.course,
                self.id,
                Some(&self.city.map()),
            )?;
            let above = self.above.as_ref().map(|a| a.shift.spot);
            let camera = self.camera;
            self.ashore();
            self.put(place.at, place.heading.to_degrees())?;
            self.know();
            self.camera = 0;
            self.view = Some((
                place.from,
                place.look,
                2. * ((place.wide / 2.).tan() * 9. / 16.).atan().to_degrees(),
            ));
            self.screen.cut();
            self.playing.event = Some(Event::Checkpoint(Box::new(Attempt {
                trial,
                place,
                preview: Some((0., false)),
                above,
                camera,
            })));
            self.play(dsf::sound::PREVIEW[0]);
            Ok(())
        })();
        if let Err(e) = opened {
            self.broken(&e);
        }
        true
    }
    pub(super) fn leave_blue(&mut self, mut a: Box<Attempt>) {
        if a.trial.objects.is_some() {
            self.city.bare();
        }
        if let Err(e) = a.trial.quit() {
            self.broken(&e);
        }
        self.hud.preview(None, false);
        if a.preview.is_some() {
            self.view = None;
            self.screen.cut();
            self.camera = a.camera;
            if let Some(spot) = a.above {
                if let Err(e) = self.rise() {
                    self.broken(&e);
                }
                if let Some(above) = &mut self.above {
                    above.shift.garage_exit(spot, 0.);
                }
                self.hub_at(Some(spot));
            }
        }
    }
    pub fn blue_wait(&self) -> bool {
        self.story_lost() || matches!(&self.playing.event,Some(Event::Checkpoint(a)) if a.preview.is_some() || a.trial.score.result.is_some())
    }
    pub(super) fn blue_key(&mut self, key: u16) -> bool {
        let Some(Event::Checkpoint(a)) = &mut self.playing.event else {
            return false;
        };
        let k = dsf::controls::in_menu(key).unwrap_or(key);
        let enter = matches!(k, key::ENTER | key::ENTER2 | key::SPACE);
        if let Some((t, no)) = &mut a.preview {
            if *t < 1.5 {
                return true;
            }
            match k {
                key::UP | key::W => *no = false,
                key::DOWN | key::S => *no = true,
                key::BACK => {
                    self.quit_event();
                    return true;
                }
                _ if enter && *no => {
                    self.quit_event();
                    return true;
                }
                _ if enter => {}
                _ => return true,
            }
            if !enter {
                self.play(dsf::sound::MOVE);
                return true;
            }
        } else if a.trial.score.result.is_some() {
            if !enter && !self.controls.is(Action::Hint, key) {
                return true;
            }
        } else {
            return false;
        }
        self.blue_begin();
        true
    }
    /// The course from its start, the first time or again
    pub(super) fn blue_begin(&mut self) {
        if let Some(Event::Checkpoint(mut a)) = self.playing.event.take() {
            if a.trial.objects.is_some() {
                self.city.bare();
            }
            self.view = None;
            self.camera = a.camera;
            self.hud.preview(None, false);
            self.screen.cut();
            if a.preview.take().is_some() {
                self.play(dsf::sound::PREVIEW[1]);
            }
            let s = a.trial.spawn;
            let res = self.put(s.at, s.heading.to_degrees()).and_then(|_| {
                self.know();
                a.trial.start(self.id, &At::of(&self.car, 0., None, None))
            });
            match res {
                Ok(()) => self.playing.event = Some(Event::Checkpoint(a)),
                Err(e) => self.broken(&e),
            }
        }
    }
    pub fn blue_objects(&mut self) -> Res<()> {
        let (objects, story) = match &mut self.playing.event {
            Some(Event::Checkpoint(a)) => (a.trial.objects.as_mut(), false),
            Some(Event::Campaign(d)) => (d.play.objects.as_mut(), true),
            None => (None, false),
        };
        if objects.is_none() && self.playing.furnished {
            self.city.bare();
        }
        self.playing.furnished = story && objects.is_some();
        if let Some(o) = objects {
            let updates = o.moved();
            self.city.furnish(&updates, o.spots())?;
        }
        Ok(())
    }
    pub fn blue_contact(&mut self, from: V3) {
        let slows = self.beyond.on(dsf::beyond::HEAVY);
        let (car, world) = (&mut self.car, &self.world);
        let hit = match &mut self.playing.event {
            Some(Event::Checkpoint(a)) => a.trial.hit_objects(car, from, slows, world, STEP),
            Some(Event::Campaign(d)) => d.play.touch(car, from, slows, world, STEP),
            None => return,
        };
        if let Err(e) = hit {
            self.quit_event();
            self.broken(&e);
        }
    }
    pub(super) fn blue_step(&mut self, at: &At) {
        let Some(Event::Checkpoint(a)) = &mut self.playing.event else {
            return;
        };
        if a.preview.is_some() || a.trial.score.result.is_some() {
            return;
        }
        let old = a.trial.score.passed;
        let placed = a.trial.objects.is_some();
        if let Err(e) = a.trial.step(STEP, at) {
            self.quit_event();
            self.broken(&e);
            return;
        }
        let s = a.trial.score;
        if placed && s.result.is_some() {
            self.city.bare();
        }
        if let Some(End::Won(pay)) = s.result {
            self.goals.got.activities.insert(a.place.network);
            self.goals.got.money = self.goals.got.money.saturating_add(pay);
            self.write_goals();
        }
        if s.passed > old {
            self.play(dsf::sound::CHECKPOINT);
        }
    }
}
