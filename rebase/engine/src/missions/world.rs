//! What the scripts ask the engine about the city: the roads of the game's Atlas, and a ray through the collision world (missionRoad*, missionLineCheck in host.lua).
//! Roads, lanes and boxes are the game's files. Part of pull request 13 by masterpasta2009 (Lewis Vigus).
use crate::{collision::World, roads::Roads};
use std::{cell::RefCell, sync::Arc};

#[derive(Default)]
pub struct Queries {
    pub roads: Roads,
    world: RefCell<Option<Arc<World>>>,
}

// the same numbers as the enum in bridge.c
const CLOSEST: i32 = 0;
const AT: i32 = 1;
const INFO: i32 = 2;
const EXITS: i32 = 3;
const RAY: i32 = 4;

impl Queries {
    pub fn new(roads: Roads) -> Queries { Queries { roads, world: RefCell::default() } }
    pub fn attach(&self, world: Arc<World>) { self.world.replace(Some(world)); }
    #[cfg(test)] pub fn hold(&self) -> std::cell::RefMut<'_, Option<Arc<World>>> { self.world.borrow_mut() }
    /// How many numbers the answer has; None: no such question. Of the exits only as many are written as there is room for
    pub fn answer(&self, op: i32, args: &[f32; 7], out: &mut [f32]) -> Option<usize> {
        let r = &self.roads;
        let n = args[0];
        let id = (n.is_finite() && n >= 0. && n.fract() == 0. && (n as usize) < r.roads.len())
            .then_some(n as u32);
        match op {
            CLOSEST => {
                let p = [args[0], args[1], args[2]].map(f64::from);
                let mut best = (f64::INFINITY, 0, 0., 0.);
                if p.iter().all(|v| v.is_finite()) {
                    for (id, s) in r.around(p[0], p[2], 120.) {
                        let (s, across) = r.along(id, s, p);
                        let s = s.clamp(0., r.roads[id as usize].long);
                        let q = r.at(id, s).0;
                        let d = (0..3).map(|i| (p[i]-q[i]).powi(2)).sum::<f64>();
                        if d < best.0 { best = (d, id, s, across); }
                    }
                }
                out[..3].copy_from_slice(&[best.1 as f32, best.2 as f32, best.3 as f32]);
                Some(3)
            }
            AT => {
                out[..6].fill(0.);
                if let Some(id) = id {
                    let s = (args[1] as f64).clamp(0., r.roads[id as usize].long);
                    let (p, d) = r.at(id, s);
                    for (v, x) in out.iter_mut().zip(p.into_iter().chain(d)) { *v = x as f32; }
                }
                Some(6)
            }
            INFO => {
                out[..3].fill(0.);
                if let Some(id) = id {
                    let long = r.roads[id as usize].long;
                    let lanes = r.lanes(id, long * 0.5);
                    let width = lanes.iter().map(|x| x.wide).sum::<f64>();
                    let driving = lanes.iter().any(|x| x.way == 1 || x.way == 2);
                    out[..3].copy_from_slice(&[long as f32, width as f32, driving as u8 as f32]);
                }
                Some(3)
            }
            EXITS => {
                let Some(id) = id else { return Some(0) };
                let links = r.ways(id, (args[1] == 1.) as u8);
                let count = links.len() * 2;
                for (pair, (road, end)) in out.chunks_exact_mut(2).zip(links) {
                    pair.copy_from_slice(&[road as f32, end as f32]);
                }
                Some(count)
            }
            RAY => {
                let from = [args[0], args[1], args[2]].map(f64::from);
                let dir = [args[3], args[4], args[5]].map(f64::from);
                let length = args[6] as f64;
                let (hit, t, n) = self.world.borrow().as_ref().map_or((false, length, [0.,1.,0.]),
                    |world| raycast::cast(world, from, dir, length));
                out[..5].copy_from_slice(&[hit as u8 as f32, t as f32, n[0] as f32, n[1] as f32, n[2] as f32]);
                Some(5)
            }
            _ => None,
        }
    }
}

mod raycast {
    use crate::{collision::{Land, World}, math::{add, dot, len, mulk, V3}};

    // The collision world's box test uses a one-metre sweep. Recover a face
    // normal from the nearest box face at the reported contact.
    fn box_normal(world: &World, p: V3, fallback: V3) -> V3 {
        let mut best = (f64::INFINITY, fallback);
        for b in world.solids(p[0], p[2], 2.) {
            if p[1] < b.lo - 1.5 || p[1] > b.hi + 1.5 { continue; }
            if let Some((h,n,_)) = b.slab(p[0],p[2]) {
                let d = (p[1]-h).abs();
                if d < best.0 { best = (d,n); }
            }
            let center = b.hull.iter().fold([0.,0.], |a,q| [a[0]+q[0],a[1]+q[1]]);
            let count = b.hull.len().max(1) as f64;
            let center = [center[0]/count,center[1]/count];
            for i in 0..b.hull.len() {
                let a=b.hull[i]; let c=b.hull[(i+1)%b.hull.len()];
                let dx=c[0]-a[0]; let dz=c[1]-a[1];
                let sq=dx*dx+dz*dz;
                if sq < 1e-9 { continue; }
                let t=(((p[0]-a[0])*dx+(p[2]-a[1])*dz)/sq).clamp(0.,1.);
                let d=(p[0]-a[0]-dx*t).hypot(p[2]-a[1]-dz*t);
                if d < best.0 {
                    let k=sq.sqrt();
                    let mut n=[dz/k,0.,-dx/k];
                    if n[0]*(center[0]-a[0])+n[2]*(center[1]-a[1]) > 0. { n=mulk(n,-1.); }
                    best=(d,n);
                }
            }
        }
        best.1
    }

    pub(super) fn cast(world: &World, from: V3, direction: V3, length: f64) -> (bool,f64,V3) {
        if !from.iter().chain(direction.iter()).all(|v| v.is_finite())
            || !length.is_finite() || length <= 0. { return (false,0.,[0.,1.,0.]); }
        let mag=len(direction);
        if mag < 1e-6 { return (false,length,[0.,1.,0.]); }
        let dir=mulk(direction,1./mag);
        let limit=length.min(300.);
        let end=add(from,dir,limit);
        let mut best=(false,length,[0.,1.,0.]);
        if let Some(&height)=world.plate.get() {
            if dir[1] < -1e-6 {
                let t=(height-from[1])/dir[1];
                if t >= 0. && t <= limit { best=(true,t,[0.,1.,0.]); }
            }
        }
        if let Some(t)=world.hit(from,end) {
            let point=add(from,dir,t);
            if t < best.1 { best=(true,t,box_normal(world,point,mulk(dir,-1.))); }
        }
        // Test terrain planes along the segment, including sloped surfaces.
        // The collision world's ground query also includes boxes, already
        // handled by the sweep above.
        let steps=(limit/2.).ceil().max(1.) as usize;
        for i in 0..=steps {
            let t=limit*i as f64/steps as f64;
            if t > best.1+2. { break; }
            let at=add(from,dir,t);
            world.surfaces(at[0],at[2],|s| {
                let denom=dot(dir,s.n);
                if s.n[1] <= 0.5 || denom >= -1e-5 { return; }
                let hit=t+(s.h-at[1])*s.n[1]/denom;
                let reach=limit/steps as f64+0.01;
                if hit < 0.01 || hit > limit || hit >= best.1 || (hit-t).abs() > reach { return; }
                let point=add(from,dir,hit);
                // Confirm that the plane is present at the intersection.
                let mut exists=false;
                world.surfaces(point[0],point[2],|q| {
                    if q.n[1] > 0.5 && (q.h-point[1]).abs() < 0.08 { exists=true; }
                });
                if exists { best=(true,hit,s.n); }
            });
            if t > 1. && t < best.1 {
                if let Some(w)=world.wall(at[0],at[1],at[2]).filter(|w| w.depth < 0.5) {
                    best=(true,t,w.n);
                }
            }
        }
        best
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn vertical_and_parallel_rays() {
            let world=World::new(vec![]);
            world.plate.set(0.).unwrap();
            let (hit,t,n)=cast(&world,[0.,10.,0.],[0.,-1.,0.],20.);
            assert!(hit && (t-10.).abs() < 1e-6);
            assert_eq!(n,[0.,1.,0.]);
            assert!(!cast(&world,[0.,10.,0.],[1.,0.,0.],20.).0);
        }
    }
}
