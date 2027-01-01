//! Free-play signs use the activity location, not the race starting grid.
use super::{
    markers::{facing, Shown},
    trial::Course,
    *,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub course: Course,
    pub network: u32,
    pub at: V3,
    pub heading: f64,
    pub title: u32,
    pub description: u32,
    pub reward: u32,
    pub from: V3,
    pub look: V3,
    pub wide: f64,
}

impl Missions {
    pub fn activities(&mut self) -> Res<Vec<Place>> {
        self.vm
            .run(include_bytes!("activities.lua"), "activities.lua")?;
        self.vm
            .call("activity_places", &[])?
            .list()
            .iter()
            .map(|v| {
                let at = |k: usize| v.list().get(k).ok_or("short activity description");
                let n = |k| {
                    at(k)?
                        .number()
                        .filter(|x| x.is_finite())
                        .ok_or("invalid activity location")
                };
                let text = |k| {
                    at(k)?
                        .text()
                        .map(id)
                        .filter(|x| *x > 0)
                        .ok_or("invalid activity text")
                };
                Ok(Place {
                    course: match at(16)?.text() {
                        Some("Checkpoints") => Course::Checkpoint(n(0)? as u32),
                        Some("Smash") => Course::Smash(n(0)? as u32),
                        _ => return Err("unknown kind of activity".into()),
                    },
                    network: n(1)? as u32,
                    at: [n(2)?, n(3)?, n(4)?],
                    heading: n(5)?,
                    title: text(6)?,
                    description: text(7)?,
                    reward: n(8)? as u32,
                    from: [n(9)?, n(10)?, n(11)?],
                    look: [n(12)?, n(13)?, n(14)?],
                    wide: n(15)?,
                })
            })
            .collect()
    }
}

// proximityRadii.Activity.Near in activechallengeshotspotinterface.lua.
pub fn nearest(all: &[Place], point: V3) -> Option<Place> {
    all.iter()
        .map(|p| (len(sub(point, p.at)), *p))
        .filter(|q| q.0 <= 25.)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|q| q.1)
}

// targetstyles.lua, targetStyleInWorldVisible. The original creates
// two facing world meshes, plus a separate terrain disc (0x52AD70).
pub fn shown(all: &[Place], won: &BTreeSet<u32>, eye: V3, look: V3) -> Vec<Shown> {
    let mut near: Vec<_> = all
        .iter()
        .map(|p| (len(sub(p.at, eye)), p))
        .filter(|q| q.0 < crate::progress::DRAW)
        .collect();
    near.sort_by(|a, b| b.0.total_cmp(&a.0));
    near.into_iter()
        .flat_map(|(dist, p)| {
            let opacity = ((crate::progress::DRAW - dist) / 25.).min(1.) / 255.;
            [
                Shown {
                    gadget: 270,
                    axes: facing(look, [9.; 3]),
                    at: p.at,
                    colour: [1., 1., 1., 200. * opacity],
                },
                Shown {
                    gadget: if won.contains(&p.network) { 274 } else { 267 },
                    axes: facing(look, [1.9; 3]),
                    at: add(p.at, [0., 1., 0.], 7.9),
                    colour: [1., 1., 1., 220. * opacity],
                },
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const NORTH: V3 = [0., 0., 1.];
    #[test]
    fn only_listed_places_invite_and_change_after_winning() {
        let Ok(game) = crate::data::need_game() else {
            return;
        };
        let world = Arc::new(World::new(
            crate::data::map(&game)
                .unwrap()
                .collision(|_| true)
                .unwrap(),
        ));
        let mut m = Missions::new(&game, world, true).unwrap();
        let all = m.activities().unwrap();
        assert_eq!(all.len(), 13);
        assert_eq!(all.iter().filter(|p| matches!(p.course, Course::Smash(_))).count(), 4);
        assert_eq!(all.iter().map(|p| p.network).collect::<BTreeSet<_>>().len(), 13);
        let mut won = BTreeSet::new();
        for p in &all {
            assert!(p.reward > 0 && len(sub(p.from, p.look)) > 0.1 && p.wide > 0.);
            let one = std::slice::from_ref(p);
            assert!(nearest(one, add(p.at, NORTH, 25.1)).is_none());
            assert_eq!(
                nearest(one, add(p.at, NORTH, 24.9)).unwrap().network,
                p.network
            );
            let before = shown(one, &won, p.at, NORTH);
            assert_eq!((before[0].gadget, before[1].gadget), (270, 267));
            assert!(won.insert(p.network));
            assert_eq!(shown(one, &won, p.at, NORTH)[1].gadget, 274);
            assert!(shown(one, &won, add(p.at, NORTH, 500.), NORTH).is_empty());
        }
    }
}
