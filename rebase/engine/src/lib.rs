//! Driving in the city, rewritten from the former web version. `sim` parts do not touch the window or the graphics card.
pub mod log; pub mod origin;
pub mod math;
pub mod json;
pub mod png;
pub mod jobs; pub mod pace;
pub mod bundle; pub mod pack;
pub mod map; pub mod maps;
pub mod cars; pub mod carfile; pub mod handling;
pub mod lang; pub mod media; pub mod scenes;
pub mod data;
pub mod collision;
pub mod vehicle; pub mod damage; pub mod boost;
pub mod stunts; pub mod controls; pub mod pad; pub mod wheel; pub mod depth; pub mod xr; pub mod camera; pub mod shift;
pub mod canvas;
pub mod vk;
#[cfg(not(metal))] pub mod gpu; #[cfg(not(metal))] pub mod blank;
#[cfg(metal)] #[path = "metal.rs"] pub mod gpu;
pub mod system; pub mod font; pub mod win;
pub mod relief;
pub mod render; pub mod shadow; pub mod sky;
pub mod clouds; pub mod guard; pub mod script; pub mod mods; pub mod safe; pub mod sdk; pub mod hd; pub mod nr; pub mod d3d; pub mod regen; pub mod nrd; #[cfg(not(metal))] pub mod fsr; #[cfg(metal)] #[path = "fx.rs"] pub mod fsr; pub mod dlss;
pub mod city; pub mod cull;
pub mod carmodel;
pub mod smoke; pub mod effects; pub mod debris; pub mod rain; pub mod water; pub mod roads; pub mod traffic; pub mod police; pub mod pilot; pub mod people; pub mod moves; pub mod props; pub mod litter; pub mod sound; pub mod wwise; pub mod vorbis;
pub mod hud; pub mod beyond; pub mod iris; pub mod progress; pub mod discord; pub mod telemetry; pub mod update;
pub mod take; pub mod film; pub mod cast; pub mod recipe; pub mod cutscene; pub mod follow;

pub mod missions;
