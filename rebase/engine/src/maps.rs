//! Roughness and small slopes of real materials for the Modern look, from ambientCG (CC0 1.0), made by maps.py. The game says nothing about roughness, so which map fits what is chosen here by eye.
use crate::{gpu::*, map::Material, png};

/// In this order they lie behind each other on the graphics card; metres one of them covers
const MAPS: [(&[u8], f32); 7] = [(include_bytes!("maps/asphalt.png"), 2.), (include_bytes!("maps/pavement.png"), 2.), (include_bytes!("maps/concrete.png"), 3.), (include_bytes!("maps/brick.png"), 2.4), (include_bytes!("maps/plaster.png"), 2.), (include_bytes!("maps/planks.png"), 2.4), (include_bytes!("maps/metal.png"), 3.)];
/// What the 1024 facade tiles of the game are made of, 32 in a row as in the atlas: c concrete or stone, b brick, p plaster, w wood, m metal, . signs and mixtures, left as they are
const WALLS: [&[u8; 32]; 32] = [
    b"cpbppbmmmwmmmmmmmmmmmmmmbppcmppp", b"mccpppbbbbbcpmppmcppppcccccbbppp", b"bcwwcppbcpwppppppcpppppbbpppwppp", b"pbbbbccpbpbppccpcbwbmbbcbbcbbbbb",
    b"pbpbbpbpbbpccccccmcccccbcccccccc", b"mcccccccccmccpcccmcmcccccccccccc", b"ccccccccccbbccpmcmcccmcmmcbccbbm", b"bcccccccccwpmmccccmccbbbbccccbbc",
    b"cccmcbcccccmcmppccccccccccmmmmcc", b"ccmccccmccccmcccccmcccccmmcmpccc", b"cccmcmcc...mmcmmcmwmmmmmmmmmm.bb", b"bbbbbbb...cccmcccmccpcc.mmm.mcmm",
    b"..m.mw.ccmmmpm.......mmm.mmmw...", b"..ccwwcccccm....................", b"m.mm..ccmccmwcpppmbmmmmmmwbbbbbc", b"cpmppmccccppmmmmmmmmpppmmmwwwmmm",
    b"mmmmcpbbbpmmmmmmcmmmmmcpcpmmmmcm", b"pppmbmmwpm...wpbbmmmmmmpbbwmpmmm", b"bcccppcmmbbmmwbppmbcccbbbbbpcpcc", b"pcccccccbcpcccccwcpbccmcppccccmc",
    b"ccccmmpmccccccpmpccccccmmccppccm", b"cpcpppbbmcppppbpbmbbbbbcbbbbbccp", b"ppbppccpwwbbbbpppbmwmmwbbcbccccb", b"bbbppwwwmbbbbbppbbbcbppbbcpbbppb",
    b"bbwppmmpbbcccbbbpwwwpmccwc.pmmpc", b"mbcmmmmm.ppp.pcppm.bpccpcbppbbbc", b"bbpppbbbppp.pppwbwwbppbwppbbbbww", b"wpccppwwwwwbbbbpcppwbbbbbbbppppp",
    b"wccwwwbbwwpbwbppppwwwwwwwwwwwppp", b"pppwwwwbwppppppwwpbwwwwwwwwwwppp", b"pwwwwwwwww.wpwwpbppwwpcwbwpbwwbw", b"wwwwwwwwwwwwwwwpwwwwwc...ccccccb",
];
const ROADS: [&str; 8] = ["_lane", "road_chevron", "road_generic_tile", "road_patchy_tile", "road_hills_road_", "road_whitepaint", "terr_tarmac", "alley_tile"]; const PAVEMENTS: [&str; 8] = ["pavement", "kerb", "concrete", "terrain_tiles", "terrain_paving", "terr_trims", "gen_metal_", "canopy"];

/// Close pictures of grass, rock and earth and wide ones of land and far hills, from Poly Haven (CC0), made by ground.py
const GROUNDS: [&[u8]; 5] = [include_bytes!("maps/ground-grass.png"), include_bytes!("maps/ground-rock.png"), include_bytes!("maps/ground-earth.png"), include_bytes!("maps/ground-wide.png"), include_bytes!("maps/ground-far.png")];
/// What bare ground is made of, by its name in the game: its first picture and the one it changes into. 0 nothing of this, 1 grass, 2 rock, 3 earth, 4 the hills around the city
pub fn nature(path: &str) -> [u32; 2] {
    if path.contains("marin_lowpoly") { return [4; 2]; } if !path.starts_with("terrain/") || path.contains("decal") { return [0; 2]; } let file = path.trim_start_matches("terrain/"); let name = if let Some(b) = file.strip_prefix("blends/") { b.trim_start_matches("blend_mtl/") } else { file.split('/').next().unwrap_or(file) }; let name = name.replace("blend", "").replace("_overpass", "").replace(".matxml", "");
    const WORDS: [(&str, u32); 27] = [("grassdryrocks", 1), ("grassdryrocky", 1), ("grassdry", 1), ("grass", 1), ("clumpedplants", 1), ("foliage", 1), ("flowerbeds", 1), ("gravel", 3), ("rock", 2), ("cliff", 2), ("boulder", 2), ("dirt", 3), ("mud", 3), ("sand", 3), ("bank", 3), ("pavement", 0), ("paving", 0), ("pavingblocks", 0), ("road_patchy", 0), ("tarmac", 0), ("tarmak", 0), ("cobbles", 0), ("planks", 0), ("tennis", 0), ("concrete", 0), ("road_3", 0), ("hills_road", 0)];
    let mut found: Vec<(usize, u32)> = WORDS.iter().filter_map(|(w, k)| name.find(w).map(|at| (at, *k))).collect(); for (w, k) in WORDS { if let Some(at) = name.rfind(w) { found.push((at, k)); } } found.sort(); let (Some(a), Some(b)) = (found.first(), found.last()) else { return [0; 2] }; if path.contains("blends/") { [a.1, b.1] } else { [a.1; 2] }
}

/// The number of the map for a thing that is not a facade tile, by its name in the game
fn kind(m: &Material) -> Option<usize> {
    let p = m.path.as_str(); if m.leaf || m.window || m.wet() || m.atlas() || m.blend() { return None; } let ground = p.starts_with("roads/") || p.starts_with("terrain/"); if ground && p.contains("grass") { return None; }
    if ground && ROADS.iter().any(|s| p.contains(s)) { Some(0) } else if ground && PAVEMENTS[..6].iter().any(|s| p.contains(s)) { Some(1) } else if p.starts_with("buildings/") && p.contains("concrete") { Some(2) } else if p.starts_with("buildings/") && p.contains("bridge_") { Some(6) } else { None }
}
pub struct Maps { ground: u32, first: u32, kinds: u32, pub pictures: Vec<Image> }
impl Maps {
    pub fn new() -> Result<Maps, String> {
        let mut pictures = vec![]; for (file, _) in MAPS { let mut i = png::read(file)?; for q in i.px.chunks_exact_mut(4) { let f = |x: u8| (x as f32 / 255. - 0.5) * 2.; let s = f(q[1]).powi(2) + f(q[2]).powi(2); q[3] = (s.min(1.).sqrt() * 255. + 0.5) as u8; } pictures.push(Image::picture(i.w, i.h, &i.px, RGBA8, true)?); }
        if pictures.windows(2).any(|p| p[1].tex != p[0].tex + 1) { return Err("The maps of roughness do not lie one behind another".into()); } let first = pictures[0].tex;
        let close = GROUNDS.iter().map(|f| { let i = png::read(f)?; Image::picture(i.w, i.h, &i.px, RGBA8, true) }).collect::<Result<Vec<_>, String>>()?; if close.windows(2).any(|p| p[1].tex != p[0].tex + 1) { return Err("The pictures of the ground do not lie one behind another".into()); } let ground = close[0].tex; pictures.extend(close);
        let walls: Vec<u8> = WALLS.iter().flat_map(|r| r.iter()).map(|c| b".cbpwm".iter().position(|k| k == c).unwrap_or(0) as u8 * 50).collect(); let k = Image::still(32, 32, 1, 1, R8)?; k.send(&walls, &[0], [0, 0, 32, 32, 1]); let kinds = k.tex; pictures.push(k); Ok(Maps { ground, first, kinds, pictures })
    }
    /// Natural ground: the number of its first picture, and below 0 what it is made of (`nature`, 8 * the first + the second)
    /// For a material: its map (of an atlas: the first one of the walls), the map of kinds of its tiles, how many times it repeats in a metre
    pub fn of(&self, m: &Material) -> (u32, u32, f32) { let [a, b] = nature(&m.path); if a + b > 0 { return (self.ground, !0, -((a * 8 + b) as f32)); } if m.atlas() { (self.first + 2, self.kinds, 0.) } else { kind(m).map_or((!0, !0, 0.), |k| (self.first + k as u32, !0, 1. / MAPS[k].1)) } }
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn ground_is_known_by_its_name() { for (path, want) in [("terrain/terr_grass_dry/terrain_specular.matxml", [1, 1]), ("terrain/blends/blend_grassdry_terrrocks.matxml", [1, 2]), ("terrain/blends/blend_sandgrass_grassdry.matxml", [3, 1]), ("terrain/blends/blend_terrdirt_tarmac_overpass.matxml", [3, 0]), ("terrain/blends/blend_pavement_sand.matxml", [0, 3]), ("terrain/blends/blend_grass_dry_terr_mud.matxml", [1, 3]), ("terrain/blends/blend_terrrockscliffboulders_terrrockscliffmain.matxml", [2, 2]), ("terrain/terr_tarmac/terrain_specular.matxml", [0, 0]), ("r:/resources/megamesh/sf_marin_lowpoly.matxml", [4, 4]), ("roads/terr_trims/default.matxml", [0, 0]), ("terrain/road_hills_gravel/terrain_specular.matxml", [3, 3])] { assert_eq!(nature(path), want, "{path}"); } }
}
