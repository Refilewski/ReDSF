use super::*;
use dsf::missions::MissionVehicle;

const FIRST_MISSION_CAR: u64 = 1 << 31;
const LAST_MISSION_CAR: u64 = 1 << 32;
pub(super) fn mission_car_id(id: u64) -> Option<u32> {
    (FIRST_MISSION_CAR..LAST_MISSION_CAR).contains(&id).then(|| (id-FIRST_MISSION_CAR) as u32)
}

impl Game {
    /// Mirror the Lua vehicles into the same scene and collision list as traffic.
    pub(super) fn sync_mission_vehicles(&mut self, vehicles: &[MissionVehicle]) -> Vec<(u32, f64)> {
        self.mission_damage_disabled.clear();
        self.traffic.cars.retain(|c| {
            !(FIRST_MISSION_CAR..LAST_MISSION_CAR).contains(&c.id)
                || vehicles.iter().any(|v| FIRST_MISSION_CAR + v.id as u64 == c.id)
        });
        let mut damage = Vec::new();
        for v in vehicles {
            let id = FIRST_MISSION_CAR + v.id as u64;
            if v.damage_disabled { self.mission_damage_disabled.insert(id); }
            let (sn, cs) = v.heading.sin_cos();
            let axes = [[cs,0.,-sn],[0.,1.,0.],[sn,0.,cs]];
            let vel = mulk(axes[2],v.speed);
            if let Some(c) = self.traffic.cars.iter_mut().find(|c| c.id == id) {
                c.scripted_pose(v.position, axes, vel);
            } else {
                let model = if let Some(i) = self.kinds.iter().position(|k| k.0 == v.model) {
                    i
                } else {
                    if self.mission_bad_models.contains(&v.model) { continue; }
                    let loaded = (|| -> Res<()> {
                        let c = self.garage.load(v.model, 0)?;
                        let m = Model::load(&c, false)?;
                        let seat = c.seat();
                        let d = Damage::new(&c.panels, &c.drive);
                        self.kinds.push((v.model,m,[c.drive.params[40],c.drive.params[42]],seat,d));
                        self.makes.push((c.drive,0));
                        Ok(())
                    })();
                    if let Err(e) = loaded {
                        dsf::log::note(&format!("Mission vehicle {}: {e}",v.model));
                        self.mission_bad_models.insert(v.model);
                        continue;
                    }
                    self.kinds.len()-1
                };
                let size = traffic::size(&self.makes[model].0);
                self.traffic.cars.push(traffic::Other::acts(id,(model,0,size),v.position,axes,vel,vec![]));
            }
            if v.damage > 0. {
                if let Some(c) = self.traffic.cars.iter().find(|c| c.id == id) {
                    let d = self.hurt.entry(id).or_insert_with(|| self.kinds[c.model].4.clone());
                    if v.damage > d.total { d.scripted(v.damage - d.total); }
                }
            }
            if let Some(d) = self.hurt.get(&id) {
                if d.total > v.damage + 0.001 { damage.push((v.id,d.total)); }
            }
        }
        damage
    }
}
