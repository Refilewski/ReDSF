//! Draw both meshes against the same depth image as the film tokens.
use super::*;
use crate::{map::hotspot::{carpet, Disc, Layer}, missions::{markers::Shown, places}};

pub(super) struct Markers { pipe: Pipe, images: [Vec<Image>; 4], disc: Option<Image>, /* the discs seen last, laid on the ground */ carpets: std::cell::RefCell<Vec<(Disc, Vec<[f32; 9]>)>> }
#[repr(C)]
#[derive(Clone, Copy)]
struct Draw {
    vp: [f32; 16], vertices: u64, textures: [u32; 3], depth: u32,
    time: f32, alpha: f32, scroll: [f32; 4], effect: [f32; 4],
}

impl Markers {
    pub(super) fn new(layers: &[Layer; 4], disc: Option<&crate::png::Image>) -> Res<Self> {
        let load = |layer: &Layer| layer.pictures.iter().map(|p| Image::picture(p.w, p.h, &p.px, RGBA8, true)).collect::<Res<_>>();
        let pipe = gpu().graphics(&Look { vs: spv!("hotspot.vert"), fs: spv!("hotspot.frag"),
            colours: &[RGBA8], test: false, write: false, cull: false, blend: true, ..Look::default() })?;
        Ok(Self { pipe, images: [load(&layers[0])?, load(&layers[1])?, load(&layers[2])?, load(&layers[3])?],
            disc: disc.map(|p| Image::picture(p.w, p.h, &p.px, RGBA8, true)).transpose()?, carpets: Default::default() })
    }
}

/// The pink barriers at the edge of the open part of the city (locks.rs)
pub struct Walls {
    layers: [Layer; 2],
    images: [Vec<Image>; 2],
}
impl Walls {
    pub fn open(game: &std::path::Path) -> Res<Self> {
        let layers = crate::map::hotspot::barriers(game)?;
        let load = |i: usize| layers[i].pictures.iter().map(|p| Image::picture(p.w, p.h, &p.px, RGBA8, true)).collect::<Res<_>>();
        let images = [load(0)?, load(1)?];
        Ok(Self { layers, images })
    }
}
/// The two materials of the blue hotspot and its two completion states.
pub struct ActivityMarkers {
    layers: [Layer; 4],
    images: [Vec<Image>; 4],
    map: Vec<(Image,f64)>,
}
impl ActivityMarkers {
    pub fn open(game:&std::path::Path) -> Res<Self> {
        let layers = crate::map::hotspot::activities(game)?;
        let load = |i:usize| layers[i].pictures.iter().map(|p| Image::picture(p.w,p.h,&p.px,RGBA8,true)).collect::<Res<_>>();
        let images = [load(0)?,load(1)?,load(2)?,load(3)?];
        let map = crate::map::gadgets(game,&[287,284])?.into_iter().map(|e| {
            let p=e.image;
            Ok((upload(p.w,p.h,&premultiplied(&p.px))?,e.reach))
        }).collect::<Res<_>>()?;
        Ok(Self{layers,images,map})
    }
    pub fn mark(&self, at:V3, won:bool) -> Mark {
        let (icon,r)=&self.map[won as usize];
        Mark {tex:icon.tex,at,r:35.*r,colour:[1.;4],rim:false,front:None}
    }
}
impl Hud {
    pub fn activity_signs(&self, art:&ActivityMarkers, all:&[Shown], cam:&Cam, depth:Option<u32>) {
        let Some(m)=&self.markers else{return};
        gpu().bind(&m.pipe);
        for s in all {
            let parts:&[usize]=match s.gadget {270=>&[1,0],267=>&[2],274=>&[3],_=>continue};
            for &i in parts {
                let (layer,images)=(&art.layers[i],&art.images[i]);
                gpu().push(&Draw{ vp:f(super::gates::placed(&cam.vp,&s.axes,sub(s.at,cam.eye))),
                    vertices:gpu().put(bytes(&layer.vertices)).2,
                    textures:std::array::from_fn(|j|images.get(j).map_or(0,|p|p.tex)),
                    depth:depth.map_or(0,|t|t+1),time:self.beat as f32,alpha:s.colour[3] as f32*layer.alpha,
                    scroll:layer.scroll,effect:layer.effect });
                gpu().draw(layer.vertices.len() as u32,1);
            }
        }
    }
    /// all: Lock::shown, the farthest first. Of the material of the wall only the values are the game's; how they work together is like the veil of a token, a guess
    pub fn walls(&self, art: &Walls, all: &[(i32, [V3; 3], V3, [f64; 4])], cam: &Cam, depth: Option<u32>) {
        let Some(m) = &self.markers else { return };
        if !all.is_empty() { gpu().bind(&m.pipe); }
        for (id, axes, at, colour) in all {
            let i = (*id != crate::locks::WALL) as usize;
            let (layer, images) = (&art.layers[i], &art.images[i]);
            let corners: Vec<_> = layer.vertices.iter().map(|v| { let mut v = *v; for k in 0..3 { v[3 + k] *= colour[k] as f32; } v }).collect();
            gpu().push(&Draw { vp: f(super::gates::placed(&cam.vp, axes, sub(*at, cam.eye))), vertices: gpu().put(bytes(&corners)).2,
                textures: std::array::from_fn(|j| images.get(j).map_or(0, |p| p.tex)), depth: depth.map_or(0, |t| t + 1),
                time: self.beat as f32, alpha: colour[3] as f32 * layer.alpha, scroll: layer.scroll, effect: layer.effect });
            gpu().draw(corners.len() as u32, 1);
        }
    }
    /// The dark discs on the road under the places to go to
    pub fn discs(&self, all: &[Disc], cam: &Cam, depth: Option<u32>, ground: &dyn Fn(f64, f64, f64) -> Option<f64>) {
        let Some((m, disc)) = self.markers.as_ref().and_then(|m| Some((m, m.disc.as_ref()?))) else { return };
        let mut laid = m.carpets.borrow_mut(); laid.retain(|c| all.contains(&c.0));
        if !all.is_empty() { gpu().bind(&m.pipe); }
        for d in all.iter().filter(|d| d.colour[3] > 0.) {
            let now; let v = if let Some(c) = laid.iter().position(|c| c.0 == *d) { &laid[c].1 } else { let (v, whole) = carpet(d, ground); if whole { laid.push((*d, v)); &laid[laid.len() - 1].1 } else { now = v; &now } };
            let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
            gpu().push(&Draw { vp: f(super::gates::placed(&cam.vp, &axes, sub(d.at, cam.eye))), vertices: gpu().put(bytes(v)).2, textures: [disc.tex, 0, 0],
                depth: depth.map_or(0, |t| t + 1), time: 0., alpha: 1., scroll: [0.; 4], effect: [0.; 4] });
            gpu().draw(v.len() as u32, 1);
        }
    }
    /// The dares in the city (missions/places.rs)
    pub fn dare_signs(&self, media: &Media, all: &[Shown], cam: &Cam, depth: Option<u32>) {
        let (Some(markers), Some(layers)) = (&self.markers, &media.markers) else { return };
        gpu().bind(&markers.pipe);
        for s in all {
            let i = if s.gadget == places::COLUMN { 2 } else { 3 };
            let (layer, images) = (&layers[i], &markers.images[i]);
            gpu().push(&Draw { vp: f(super::gates::placed(&cam.vp, &s.axes, sub(s.at, cam.eye))), vertices: gpu().put(bytes(&layer.vertices)).2,
                textures: std::array::from_fn(|j| images.get(j).map_or(0, |p| p.tex)), depth: depth.map_or(0, |t| t + 1),
                time: self.beat as f32, alpha: s.colour[3] as f32 * layer.alpha, scroll: layer.scroll, effect: layer.effect });
            gpu().draw(layer.vertices.len() as u32, 1);
        }
    }
    pub fn garage_lights(&self, media: &Media, got: &Progress, cam: &Cam, depth: Option<u32>) {
        let (Some(markers), Some(layers)) = (&self.markers, &media.markers) else { return };
        for depot in media.depots.iter().filter(|d| got.garages.contains(&d.id) && self.leads(d.at)) {
            let from = sub(depot.at, cam.eye);
            let distance = len(from);
            if distance > progress::DRAW || dot(from, cam.rz) < -60. { continue; }
            // garagesystem.lua. The interpolation between the column's alpha limits
            // and the fade at the draw limit still need a recording.
            let fade = ((progress::DRAW - distance) / 25.).min(1.);
            gpu().bind(&markers.pipe);
            for i in [1, 0] {
                let layer = &layers[i];
                let images = &markers.images[i];
                let mut vp = cam.vp;
                let origin = add(from, [0., 1., 0.], if i == 0 { 0.5 } else { 1. });
                let right = norm([cam.right[0], 0., cam.right[2]]);
                for j in 0..4 {
                    let [x, y, z] = [vp[j], vp[4+j], vp[8+j]];
                    vp[12+j] += dot([x,y,z], origin);
                    if i == 1 {
                        vp[j] = right[0]*x + right[2]*z;
                        vp[8+j] = right[0]*z - right[2]*x;
                    }
                }
                let alpha = fade * if i == 1 { mix(100./255., 1., (distance / 120.).min(1.)) } else { 1. };
                let scroll = layer.scroll;
                gpu().push(&Draw { vp: f(vp), vertices: gpu().put(bytes(&layer.vertices)).2,
                    textures: std::array::from_fn(|j| images.get(j).map_or(0, |p| p.tex)),
                    depth: depth.map_or(0, |t| t + 1), time: self.beat as f32,
                    alpha: alpha as f32 * layer.alpha, scroll, effect: layer.effect });
                gpu().draw(layer.vertices.len() as u32, 1);
            }
        }
    }
}
