//! Cars a task asks for and trailers to drive under. The scripts only name their models; the map of the game marks them itself: Driver.exe 0x75F9C0 (cars), 0x75CEE0 (arrows).
use super::{lua::Value, markers::{facing, Shown}}; use crate::{math::*, trailer::{spot, Rig}, traffic::Other};
use std::collections::HashSet;
/// The sign over a car is seen from this near, the one on the map from this far, and how large that one is
const OVER: f64 = 100.; const ON_MAP: f64 = 300.; const WIDE: f64 = 20.; pub const SPOT: i32 = 4;
#[derive(Clone, Debug, PartialEq)] struct Cars { models: HashSet<u32>, without: HashSet<u64>, gadget: i32, scale: f64, up: f64, colour: [f64; 4] }
#[derive(Clone, Debug, PartialEq)] struct Arrow { gadget: i32, axes: [V3; 3], at: V3, colour: [f64; 4] }
#[derive(Clone, Debug, PartialEq)] struct Arrows { model: u32, radius: f64, without: HashSet<u64>, all: Vec<Arrow> }
#[derive(Clone, Default, Debug, PartialEq)] pub struct Marked { cars: Option<Cars>, arrows: Option<Arrows> }
fn many<const N: usize>(v: &Value) -> Option<[f64; N]> { v.list().iter().map(Value::number).collect::<Option<Vec<_>>>()?.try_into().ok() }
fn set<T: std::hash::Hash + Eq>(v: &Value, f: impl Fn(f64) -> T) -> HashSet<T> { v.list().iter().filter_map(Value::number).map(f).collect() }
impl Marked {
    /// What mission_marked() says (markers.lua)
    pub fn read(v: &Value) -> Marked {
        let l = v.list(); let get = |i: usize| l.get(i).map(Value::list).unwrap_or_default();
        let c = get(0); let cars = (|| Some(Cars { models: set(c.first()?, |x| x as u32), without: set(c.get(1)?, |x| x as u64), gadget: c.get(2)?.number()? as i32, scale: c.get(3)?.number()?, up: c.get(4)?.number()?, colour: many(c.get(5)?)? }))();
        let a = get(1); let arrows = (|| Some(Arrows { model: a.first()?.number()? as u32, radius: a.get(1)?.number()?, without: set(a.get(2)?, |x| x as u64),
            all: a.get(3)?.list().iter().filter_map(|a| { let a = a.list(); let k: V3 = many(a.get(1)?)?; let m: [f64; 12] = many(a.get(3)?)?; let row = |i: usize| [m[3 * i], m[3 * i + 1], m[3 * i + 2]]; Some(Arrow { gadget: a.first()?.number()? as i32, axes: std::array::from_fn(|i| mulk(row(i), k[i])), at: row(3), colour: many(a.get(2)?)? }) }).collect() }))();
        Marked { cars, arrows }
    }
    pub fn nothing(&self) -> bool { self.cars.is_none() && self.arrows.is_none() }
    /// The signs over the cars and the arrows beside the trailers. me: the player's car; kind: the game's number of a car's model and what is known for towing it
    pub fn world(&self, cars: &[Other], kind: impl Fn(&Other) -> Option<(u32, Option<Rig>)>, me: V3, look: V3) -> Vec<Shown> {
        let mut out = vec![]; if self.nothing() { return out; }
        for c in cars {
            let Some((model, rig)) = kind(c) else { continue }; let far = len(sub(c.pos, me)); let lead = c.tow.map(|t| t.lead);
            if let Some(q) = self.cars.as_ref().filter(|q| far < OVER && q.models.contains(&model) && !q.without.contains(&c.id)) { out.push(Shown { gadget: q.gadget, axes: facing(look, [q.scale; 3]), at: add(c.pos, [0., c.size.hi[1] + q.up, 0.], 1.), colour: q.colour }); }
            if let Some(q) = self.arrows.as_ref().filter(|q| far < q.radius && q.model == model && !q.without.contains(&c.id) && lead.is_none_or(|l| !q.without.contains(&l))) {
                let up = rig.map_or(0., |r| r.up); let turn = |v: V3| add(add(mulk(c.x, v[0]), c.y, v[1]), c.z, v[2]);
                out.extend(q.all.iter().map(|a| Shown { gadget: a.gadget, axes: a.axes.map(turn), at: spot(c, [a.at[0], a.at[1] + up, a.at[2]]), colour: a.colour }));
            }
        } out
    }
    /// The same cars on the map: picture, place, how large, colour
    pub fn map(&self, cars: &[Other], model: impl Fn(&Other) -> Option<u32>, me: V3) -> Vec<(i32, V3, f64, [f64; 4])> {
        let Some(q) = &self.cars else { return vec![] }; cars.iter().filter(|c| len(sub(c.pos, me)) < ON_MAP && !q.without.contains(&c.id) && model(c).is_some_and(|m| q.models.contains(&m))).map(|c| (SPOT, c.pos, WIDE, q.colour)).collect()
    }
}
