//! Temporary models use the same car contact and moving bodies as street
//! furniture, but a separate set of renderer slots (City::furnish).
use super::*;
use crate::{
    map::{Map, Spot},
    props::{Moved, Props, NOTHING},
};

/// from: the function of the scripts that lists them
pub(in crate::missions) fn read(vm: &mut Vm, from: &str, game: &Path, map: Option<&Map>) -> Res<Vec<Spot>> {
    let rows = vm.call(from, &[])?;
    if rows.list().is_empty() {
        return Ok(vec![]);
    }
    if rows.list().len() > 64 {
        return Err("PropSystem.CreateRuntimeProps: not enough model slots".into());
    }
    let mut list = vec![];
    for v in rows.list() {
        let a = v.list();
        let id = a
            .first()
            .and_then(Value::text)
            .and_then(|id| u64::from_str_radix(id.trim_start_matches("0x"), 16).ok())
            .ok_or("bad runtime prop UID")?;
        let mut m = [[0.; 3]; 4];
        for (index, x) in m.iter_mut().flatten().enumerate() {
            *x = a
                .get(1 + index)
                .and_then(Value::number)
                .filter(|x| x.is_finite())
                .ok_or("bad runtime prop matrix")?;
        }
        list.push((id, m));
    }
    let file;
    let map = match map {
        Some(m) => m,
        None => {
            file = crate::data::map(game)?;
            &file
        }
    };
    map.dressing(&list)
        .into_iter()
        .map(|s| s.ok_or_else(|| "PropSystem.CreateRuntimeProps: no city model".into()))
        .collect()
}

pub struct Objects {
    physics: Props,
    first: bool,
}
impl Objects {
    pub(in crate::missions) fn new(spots: Vec<Spot>) -> Self {
        Self {
            physics: Props::new(spots),
            first: true,
        }
    }
    pub fn spots(&self) -> &[Spot] {
        self.physics.spots()
    }
    pub fn moved(&mut self) -> Vec<Moved> {
        let mut out = vec![];
        if std::mem::take(&mut self.first) {
            for (i, s) in self.spots().iter().enumerate() {
                out.push(Moved {
                    spot: i as u32,
                    bit: s.bits.len() + 1,
                    hidden: false,
                    cell: s.cell,
                    n: s.n,
                    from: s.middle(),
                    at: s.middle(),
                    turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                    rests: true,
                });
            }
        }
        for mut m in self.physics.moved() {
            // The city has a permanent level for the whole model. In a
            // temporary slot it follows all the pieces instead (Map::wreck).
            if m.bit == 0 {
                m.bit = self.spots()[m.spot as usize].bits.len() + 1;
            }
            out.push(m);
        }
        out
    }
    /// One step for them and the car; what it smashes the scripts are told
    pub(in crate::missions) fn hit(&mut self, vm: &mut Vm, car: &mut Vehicle, from: V3, slows: bool, world: &World, dt: f64) -> Res<()> {
        self.physics.step(world, dt);
        for (_, _, _, id) in self.physics.car_from(car, from, slows) {
            if id != NOTHING {
                vm.call("runtime_hit", &[((id + 1) as f64).into()])?;
            }
        }
        Ok(())
    }
}
impl Trial {
    pub fn hit_objects(
        &mut self,
        car: &mut Vehicle,
        from: V3,
        slows: bool,
        world: &World,
        dt: f64,
    ) -> Res<()> {
        let Some(o) = self.objects.as_mut() else {
            return Ok(());
        };
        o.hit(&mut self.session.vm, car, from, slows, world, dt)
    }
}
