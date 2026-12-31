mod raycast {
    use super::*;
    use crate::{collision::{Land, World}, math::{add, dot, len, mulk, V3}};

    extern "C" {
        #[link_name="redsf51_lua_pushlightuserdata"]
        fn push_ptr(l: *mut State, p: *mut c_void);
        #[link_name="redsf51_lua_touserdata"]
        fn get_ptr(l: *mut State, i: c_int) -> *mut c_void;
        #[link_name="redsf51_lua_pushcclosure"]
        fn push_fn(l: *mut State, f: unsafe extern "C" fn(*mut State)->c_int, n: c_int);
    }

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

    fn cast(world: &World, from: V3, direction: V3, length: f64) -> (bool,f64,V3) {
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

    unsafe extern "C" fn check(l: *mut State) -> c_int {
        let world=&*(get_ptr(l,-10003) as *const World);
        let from=[1,2,3].map(|i| lua_tonumber(l,i) as f64);
        let dir=[4,5,6].map(|i| lua_tonumber(l,i) as f64);
        let length=lua_tonumber(l,7) as f64;
        let (hit,t,n)=cast(world,from,dir,length);
        lua_pushboolean(l,hit as c_int);
        for v in [t,n[0],n[1],n[2]] { lua_pushnumber(l,v as f32); }
        5
    }

    pub(super) fn install(vm: &mut Missions, world: &World) {
        unsafe {
            push_ptr(vm.lua,world as *const World as *mut c_void);
            push_fn(vm.lua,check,1);
            lua_setfield(vm.lua,-10002,b"missionLineCheck\0".as_ptr() as _);
        }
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

impl NativeMissions {
    /// Attach the same collision world used by the game. The Lua closure points
    /// into the Arc allocation, which remains owned for the VM's lifetime.
    pub fn attach_world(&mut self, world: std::sync::Arc<crate::collision::World>) {
        raycast::install(&mut self.vm, &world);
        self.land = Some(world);
    }
}
