//! The dares that stand in the city, as in activechallengeshotspotinterface.lua and targetstyles.lua ("In world icon"): a column, the picture of a dare over it, and the invitation beside it. Only what can be played stands there; a dare that was won is gone.
use super::{markers::{facing, Shown}, Dare};
use crate::{math::*, progress::DRAW};
use std::collections::BTreeSet;
/// dareInWorldIconSettings: which model, its scale, how high it stands
pub const COLUMN: i32 = 275; pub const PICTURE: i32 = 271; const WIDE: V3 = [8., 5., 1.]; const BIG: V3 = [0.9; 3]; const HIGH: f64 = 3.;
/// proximityRadii.Dare.Near: metres to be invited
pub const NEAR: f64 = 25.;
/// The ones that stand there now. busy: the dare that runs
pub fn standing<'a>(all: impl Iterator<Item = &'a Dare>, won: &'a BTreeSet<u32>, busy: Option<u32>) -> impl Iterator<Item = &'a Dare> { all.filter(move |d| d.lacks.is_empty() && !won.contains(&d.id) && busy != Some(d.id)) }
/// The closest one that invites from here
pub fn inviting<'a>(all: impl Iterator<Item = &'a Dare>, at: V3) -> Option<&'a Dare> { all.map(|d| (len(sub(d.at, at)), d)).filter(|d| d.0 <= NEAR).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1) }
/// How they look from here, the farthest first. look: where the camera looks. The fade at the limit is that of the garages' lights, not measured
pub fn shown<'a>(all: impl Iterator<Item = &'a Dare>, eye: V3, look: V3) -> Vec<Shown> {
    let mut near: Vec<_> = all.map(|d| (len(sub(d.at, eye)), d)).filter(|d| d.0 < DRAW).collect(); near.sort_by(|a, b| b.0.total_cmp(&a.0));
    near.into_iter().flat_map(|(far, d)| { let a = ((DRAW - far) / 25.).min(1.); let column = mix(100. / 255., 1., (far / 120.).min(1.)); [Shown { gadget: COLUMN, axes: facing(look, WIDE), at: d.at, colour: [1., 1., 1., a * column] }, Shown { gadget: PICTURE, axes: facing(look, BIG), at: add(d.at, [0., HIGH, 0.], 1.), colour: [1., 1., 1., a] }] }).collect()
}
/// What the key does, in the words of the game (Focus_look)
pub const LOOK: u32 = 220948;
/// What the invitation calls it: activityPromptText
pub fn called(kind: &str) -> Option<u32> { Some(match kind { "speed" => 236158, "stunt" => 245227, "control" => 245228, _ => return None }) }
#[cfg(test)] mod tests { use super::*;
    fn dare(id: u32, x: f64, lacks: &[&str]) -> Dare { Dare { id, chapter: 1, kind: "speed".into(), text: 0, numbers: vec![], at: [x, 0., 0.], heading: 0., pays: 0, icon: String::new(), hint: 0, from: [0.; 3], look: [0.; 3], wide: 1., lacks: lacks.iter().map(|s| s.to_string()).collect() } }
    #[test] fn only_what_can_be_played_stands_there() {
        let all = [dare(1, 0., &[]), dare(2, 10., &["towing"]), dare(3, 20., &[]), dare(4, 24., &[])]; let ids = |won: &[u32], busy| standing(all.iter(), &won.iter().copied().collect(), busy).map(|d| d.id).collect::<Vec<_>>();
        assert_eq!(ids(&[], None), [1, 3, 4]); assert_eq!(ids(&[1], None), [3, 4]); assert_eq!(ids(&[1], Some(4)), [3]);
    }
    #[test] fn the_closest_one_invites_from_25_metres() {
        let all = [dare(1, 0., &[]), dare(3, 40., &[])]; let at = |x: f64| inviting(all.iter(), [x, 0., 0.]).map(|d| d.id);
        assert_eq!([-25.1, -24.9, 19., 21., 64.9, 65.1].map(at), [None, Some(1), Some(1), Some(3), Some(3), None]);
    }
    #[test] fn they_go_far_away_and_the_column_goes_near() {
        let all = [dare(1, 0., &[]), dare(3, 200., &[])]; let see = |x: f64| shown(all.iter(), [x, 0., 0.], [1., 0., 0.]);
        assert!(see(-300.).is_empty()); assert_eq!(see(-150.).len(), 2); let two = see(-50.); assert_eq!(two.len(), 4); assert_eq!((two[0].at[0], two[2].at[0]), (200., 0.), "the farthest first");
        let near = see(0.); assert!((near[2].colour[3] - 100. / 255.).abs() < 1e-9 && near[3].colour[3] == 1.); assert_eq!(near[3].at[1], 3.);
    }
}
