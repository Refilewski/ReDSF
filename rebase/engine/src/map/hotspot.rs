//! The road marker has depth. Flattening it like the map icons loses both walls of the ring.
use super::*;

pub struct Layer {
    pub vertices: Vec<[f32; 9]>,
    pub pictures: Vec<crate::png::Image>,
    pub scroll: [f32; 4],
    pub effect: [f32; 4],
    pub alpha: f32,
}

pub fn read(game: &Path) -> Res<[Layer; 2]> {
    let ids = gadget_models(game)?;
    let pack = Pack::open(&game.join("media/NonCityGadgets.fchunk"))?;
    guarded("Garage markers", || {
        for entry in root(&pack)? {
            if entry.kid(&pack, "NONR")?.is_none() { continue; }
            let lib = Library::read(&pack, entry)?;
            let mut textures = HashMap::new();
            entry.walk(&pack, "TEXC", &mut |t| {
                textures.insert(u64_(&t.down(&pack, &["UIDC"])?.read(&pack)?, 0), t.down(&pack, &["DXTC"])?);
                Ok(())
            })?;
            let mut materials = HashMap::new();
            entry.walk(&pack, "MACO", &mut |m| {
                let (_, id, _, values) = material(&pack, m)?;
                materials.insert(id, values);
                Ok(())
            })?;
            let layer = |number| -> Res<Layer> {
                let part = lib.parts.get(ids.get(&number).ok_or("missing garage model")?).ok_or("no part")?;
                let [id] = part.subs.as_slice() else { return Err("unexpected garage submeshes".into()) };
                let s = &lib.subs[id];
                let v = &lib.vbs[&s.vb];
                let [Some(p), Some(c), Some(uv)] = [POSITION, COLOUR, UV0].map(|a| v.attr(a))
                    else { return Err("missing garage vertex attribute".into()) };
                let vertices = lib.ibs[&s.ib][s.first..s.first + s.count].iter().map(|i| {
                    let i = s.base + *i as usize;
                    let (p, c, t) = (p.get(i), c.get(i).map(|x| x / 255.), uv.get(i));
                    [p[0], p[1], p[2], c[0], c[1], c[2], c[3], t[0], t[1]]
                }).collect();
                let m = &materials[&s.material];
                let values = |k: &str| std::array::from_fn(|i| m.get(k).map_or(0., |v| f32_(&v.1, 4*i)));
                let mut pictures = vec![];
                for name in ["g_texDiffuseMap", "g_texNormalTex", "g_texNoiseTex"].iter().take(if number == 211 { 3 } else { 1 }) {
                    let t = textures.get(&u64_(&m[*name].1, 0)).ok_or("missing garage texture")?;
                    pictures.push(Dds { bytes: t.read(&pack)?.into_owned() }.rgba()?);
                }
                Ok(Layer { vertices, pictures, scroll: values("g_vUVScroll"), effect: values("g_vDistEffectControls"),
                    alpha: values("g_vec4TintColour1_Alpha")[3] })
            };
            return Ok([layer(211)?, layer(307)?]);
        }
        Err("no garage markers".into())
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn garage_meshes_have_depth_and_materials() {
        let Ok(game) = crate::data::need_game() else { return };
        let [ring, column] = super::read(&game).unwrap();
        assert_eq!((ring.vertices.len(), column.vertices.len()), (1200, 126));
        assert_eq!((ring.pictures.len(), column.pictures.len()), (3, 1));
        assert_eq!(ring.alpha, 0.5);
        assert!(ring.vertices.iter().any(|v| v[2].abs() > 0.91));
        assert!(column.vertices.iter().any(|v| v[1] > 5.9));
        assert_ne!(ring.scroll[0], 0.);
        let signs = super::gadgets(&game, &[200, 251]).unwrap();
        assert_ne!(signs[0].image.px, signs[1].image.px);
    }
}

#[cfg(test)]
#[test]
fn garage_gate_matches_cutscene_prop() {
    let Ok(game) = crate::data::need_game() else { return };
    let map = crate::data::map(&game).unwrap();
    let uid = crate::props::models(&std::fs::read(game.join("Driver.exe")).unwrap()).unwrap()[&0x698b8b85];
    let list:Vec<_> = map.cells.iter().filter(|c|c.detail).flat_map(|c| instances(&c.entry.down(&map.pack,&["NONR","GEBI"]).unwrap().read(&map.pack).unwrap())).filter(|q|q.model==uid).collect();
    assert_eq!(uid,GATE);
    assert_eq!(list.len(),12);
    for id in 39..59 {
        let scene = crate::cutscene::Scene::open(&game,&id.to_string()).unwrap();
        let at = scene.things().find(|t|t.thing().0==0x698b8b85).unwrap().put(0.).unwrap().0;
        let delta = list.iter().map(|q|crate::math::len(crate::math::sub(q.m[3],at))).fold(f64::INFINITY, f64::min);
        println!("Gate {id} offset {delta:.3} m");
        assert_eq!(map.garage_gate(&scene).is_some(),delta<3.);
        let gate = crate::props::Set::new(&game,&map,&scene.things().cloned().collect::<Vec<_>>(),&mut |_,_|panic!("missing garage gate")).unwrap();
        assert_eq!(gate.spots().len(),1);
    }
}

// Driver.exe 1.04, prop key 0x698b8b85 at index 85 of 0xF33960,
// model table 0xF333D0. Keep static collision, only move the drawn instance.
pub(super) const GATE: Uid = 0x2c54f2b088491250;

impl Map {
    pub fn garage_gate(&self, scene: &crate::cutscene::Scene) -> Option<crate::props::Moved> {
        let track = scene.things().find(|t|t.thing().0==0x698b8b85)?;
        let at = track.put(0.)?.0;
        let mut nearest = None;
        let mut distance = 3.;
        for (cell,c) in self.cells.iter().enumerate().filter(|(_,c)| c.detail &&
            (at[0]-c.min[0]-CELL/2.).abs().max((at[2]-c.min[1]-CELL/2.).abs()) < CELL) {
            let data = c.entry.down(&self.pack,&["NONR","GEBI"]).ok()?.read(&self.pack).ok()?;
            for q in instances(&data).into_iter().filter(|q|q.model==GATE) {
                let d = crate::math::len(crate::math::sub(q.m[3],at));
                if d < distance {
                    distance = d;
                    nearest = Some(crate::props::Moved { cell, n:q.n, spot:0, bit:0, from:q.m[3], at:q.m[3],
                        turn:[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]], hidden:true, rests:true });
                }
            }
        }
        nearest
    }
}
