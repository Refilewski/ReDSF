//! The road marker has depth. Flattening it like the map icons loses both walls of the ring.
use super::*;

pub struct Layer {
    pub vertices: Vec<[f32; 9]>,
    pub pictures: Vec<crate::png::Image>,
    pub scroll: [f32; 4],
    pub effect: [f32; 4],
    pub alpha: f32,
}

/// The disc that lies on the road under the sign of a dare (TerrainMarker.matxml): a white circle, its colour comes from the scripts
pub fn disc(game: &Path) -> Res<crate::png::Image> {
    let misc = Pack::open(&game.join("media/SfxMisc.fchunk"))?.whole()?;
    let at = find(&misc, &[0, 0x12, 0x2b, 0xb5, 0xcf, 0xd8, 0xae, 0x29], 0).and_then(|o| find(&misc, b"DDS ", o)).ok_or("no disc for the road")?;
    let p = Dds::after(&misc, at)?.rgba()?;
    if (p.w, p.h) != (128, 128) { return Err("the disc of the road has an unknown size".into()); }
    Ok(p)
}
/// A disc on the road: its middle, colour and how wide it is
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Disc { pub at: V3, pub colour: [f64; 4], pub wide: f64 }
impl Disc {
    /// Under the sign of a dare (targetstyles.lua, targetStyleInWorldVisible)
    pub fn dare(at: V3) -> Disc { Disc { at, colour: [0.05, 0.08, 0.15, 0.7], wide: 7.5 } }
}
/// 16 points on each side, each laid on the ground by a ray from 3 m above, 0.1 m over it (Driver.exe 0x52AEF0). Triangles around `at`; true: every ray met the ground, which is not so while that part of the city is still read
pub fn carpet(d: &Disc, ground: &dyn Fn(f64, f64, f64) -> Option<f64>) -> (Vec<[f32; 9]>, bool) {
    let (mut whole, at) = (true, d.at); let c = d.colour.map(|v| v as f32);
    let points: Vec<[f32; 9]> = (0..256).map(|i| {
        let (u, v) = ((i / 16) as f64 / 15., (i % 16) as f64 / 15.); let (x, z) = ((u - 0.5) * d.wide, (v - 0.5) * d.wide);
        let y = ground(at[0] + x, at[2] + z, at[1] + 3.).filter(|h| *h > at[1] - 7.).map(|h| h - at[1]).unwrap_or_else(|| { whole = false; 0. }) + 0.1;
        [x as f32, y as f32, z as f32, c[0], c[1], c[2], c[3], u as f32, v as f32] }).collect();
    ((0..225).flat_map(|i| { let a = i / 15 * 16 + i % 15; [a, a + 1, a + 17, a, a + 17, a + 16] }).map(|i| points[i]).collect(), whole)
}

/// The ring and the column of a garage, the column and the picture of a dare
pub fn read(game: &Path) -> Res<[Layer; 4]> {
    layers(game, [(211,0), (307,0), (275,0), (271,0)])
}
/// targetStyleInWorldVisible uses the hotspot and the picture, not the
/// column used for a dare. Keep loading independent of the garage meshes.
pub fn activities(game: &Path) -> Res<[Layer; 4]> {
    layers(game, [(270,0), (270,1), (267,0), (274,0)])
}
/// A barrier at the edge of the open part of the city (locks.rs): the shining wall, and the stripes over it
pub fn barriers(game: &Path) -> Res<[Layer; 2]> {
    layers(game, [(WALL,0), (103,0)])
}
/// Its material is zapshieldzone_distortion.matxml: no picture and no UV, the pattern lies on the wall by the place, g_vDistScaleNoiseScale
const WALL: u16 = 102;
fn layers<const N: usize>(game: &Path, numbers: [(u16,usize); N]) -> Res<[Layer; N]> {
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
            let layer = |(number,index)| -> Res<Layer> {
                let part = lib.parts.get(ids.get(&number).ok_or("missing garage model")?).ok_or("no part")?;
                let parts = if number == 270 { 2 } else { 1 };
                if part.subs.len() != parts { return Err(format!("hotspot {number}: {} submeshes",part.subs.len())); }
                let id = &part.subs[index];
                let s = &lib.subs[id];
                let v = &lib.vbs[&s.vb];
                let m = &materials[&s.material];
                let values = |k: &str| std::array::from_fn(|i| m.get(k).map_or(0., |v| f32_(&v.1, 4*i)));
                let [Some(p), Some(c)] = [POSITION, COLOUR].map(|a| v.attr(a))
                    else { return Err("missing garage vertex attribute".into()) };
                let wall: [f32; 4] = values("g_vDistScaleNoiseScale");
                let uv = v.attr(UV0);
                if uv.is_none() != (number == WALL) { return Err("unexpected garage UV".into()); }
                let vertices = lib.ibs[&s.ib][s.first..s.first + s.count].iter().map(|i| {
                    let i = s.base + *i as usize;
                    let (p, c) = (p.get(i), c.get(i).map(|x| x / 255.)); let t = uv.as_ref().map_or([p[0] * wall[0], p[1] * wall[1]], |u| { let t = u.get(i); [t[0], t[1]] });
                    [p[0], p[1], p[2], c[0], c[1], c[2], c[3], t[0], t[1]]
                }).collect();
                let mut pictures = vec![];
                if number == WALL { pictures.push(crate::png::Image { w: 1, h: 1, px: vec![255; 4] }); }
                for name in ["g_texDiffuseMap", "g_texNormalTex", "g_texNoiseTex"].iter().skip(pictures.len()).take(if number == WALL { 2 } else if matches!(number, 211 | 275) || number == 270 && m.contains_key("g_texNoiseTex") && m.contains_key("g_texNormalTex") { 3 } else { 1 }) {
                    let t = textures.get(&u64_(&m[*name].1, 0)).ok_or("missing garage texture")?;
                    pictures.push(Dds { bytes: t.read(&pack)?.into_owned() }.rgba()?);
                }
                Ok(Layer { vertices, pictures, scroll: values("g_vUVScroll"), effect: values("g_vDistEffectControls"),
                    alpha: values("g_vec4TintColour1_Alpha")[3] })
            };
            return numbers.into_iter().map(layer).collect::<Res<Vec<_>>>()?.try_into().map_err(|_| "missing hotspot layers".into());
        }
        Err("no garage markers".into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_disc_follows_the_road() {
        let d = Disc::dare([100., 5., -40.]);
        let (v, whole) = carpet(&d, &|x, _, top| { assert_eq!(top, 8.); Some(5. + (x - 100.) * 0.1) });
        assert!(whole && v.len() == 15 * 15 * 6);
        for c in &v { assert!((c[1] - c[0] * 0.1 - 0.1).abs() < 1e-5 && c[0].abs() <= 3.7501 && c[2].abs() <= 3.7501, "{c:?}"); }
        // a hole in the road, or a bridge far above the street: flat there, and asked again
        let (v, whole) = carpet(&d, &|x, _, _| (x < 100.).then_some(5.).or(Some(-90.)).filter(|_| x < 103.));
        assert!(!whole && v.iter().all(|c| (c[1] - 0.1).abs() < 1e-5));
        let Ok(game) = crate::data::need_game() else { return };
        let p = disc(&game).unwrap(); let a = |x: usize, y: usize| p.px[(y * p.w as usize + x) * 4 + 3];
        assert!(a(64, 64) == 255 && a(0, 0) == 0 && a(127, 127) == 0 && a(64, 4) == 255);
    }
    #[test]
    fn a_barrier_is_a_wall_and_stripes() {
        let Ok(game) = crate::data::need_game() else { return };
        let [wall, stripes] = barriers(&game).unwrap();
        assert_eq!((wall.vertices.len(), stripes.vertices.len()), (36, 72));
        assert_eq!((wall.pictures.len(), stripes.pictures.len()), (3, 1));
        assert!(wall.effect[0] > 0. && stripes.effect[0] == 0. && wall.alpha == 0.5);
        for (l, high) in [(&wall, 5.83), (&stripes, 9.)] { assert!(l.vertices.iter().all(|v| v[0].abs() < 3.1 && (-0.1..high + 0.1).contains(&v[1]))); }
        assert!(wall.vertices.iter().any(|v| (v[7] - v[0] * 0.1).abs() < 1e-6 && v[7] != 0.));
    }
    #[test]
    fn activity_meshes_and_map() {
        let Ok(game) = crate::data::need_game() else { return };
        let layers = activities(&game).unwrap();
        for l in &layers {
            println!("{} vertices, {} textures, alpha {}", l.vertices.len(), l.pictures.len(), l.alpha);
            assert!(!l.vertices.is_empty() && !l.pictures.is_empty());
        }
        let map = gadgets(&game, &[287,284]).unwrap();
        assert_ne!(map[0].image.px, map[1].image.px);
        assert!(map.iter().all(|i| i.reach > 0. && i.image.px.chunks_exact(4).any(|p| p[3] > 0)));
    }
    #[test]
    fn garage_meshes_have_depth_and_materials() {
        let Ok(game) = crate::data::need_game() else { return };
        let [ring, column, dare, sign] = super::read(&game).unwrap();
        assert_eq!((dare.vertices.len(), sign.vertices.len()), (54, 2736));
        assert!(dare.vertices.iter().all(|v| v[1] < 1.2) && sign.vertices.iter().all(|v| v[2].abs() < 0.02));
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
/// What closes the alley of the story while the city is free: missionprops/proptypes.lua names these models, the steps of the story take
/// them away with PropSystem.DisablePropTypes. Confirmed on the city: one of the first kind stands across the alley at (427, 1765).
/// A third one, 0x2ac6b71fde591240, can be knocked over and is left to props.rs
pub const DOORS: [Uid; 2] = [0x2ac6b9da3b591250, 0x2ac6b7e9e5591240];
/// The bit of its kind, or 0
pub fn door(model: Uid) -> u8 { DOORS.iter().position(|d| *d == model).map_or(0, |i| 1 << i) }

impl Map {
    /// Every door of the city with the bit of its kind, as it is drawn
    pub fn doors(&self) -> Vec<(u8, crate::props::Moved)> {
        let mut out = vec![];
        for (cell, c) in self.cells.iter().enumerate().filter(|c| c.1.detail) {
            let Ok(data) = c.entry.down(&self.pack, &["NONR", "GEBI"]).and_then(|e| e.read(&self.pack)) else { continue };
            out.extend(instances(&data).into_iter().filter(|q| door(q.model) > 0).map(|q| (door(q.model), crate::props::Moved {
                cell, n: q.n, spot: 0, bit: 0, from: q.m[3], at: q.m[3], turn: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], hidden: true, rests: true })));
        }
        out
    }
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
