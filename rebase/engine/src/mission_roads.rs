use super::*;
use crate::roads::Roads;

extern "C" {
    #[link_name="redsf51_lua_pushlightuserdata"]
    fn lua_pushlightuserdata(l: *mut State, p: *mut c_void);
    #[link_name="redsf51_lua_touserdata"]
    fn lua_touserdata(l: *mut State, i: c_int) -> *mut c_void;
    #[link_name="redsf51_lua_pushcclosure"]
    fn lua_pushcclosure(l: *mut State, f: unsafe extern "C" fn(*mut State)->c_int, n: c_int);
    #[link_name="redsf51_lua_rawseti"]
    fn lua_rawseti(l: *mut State, i: c_int, n: c_int);
}

unsafe fn roads<'a>(l: *mut State) -> &'a Roads {
    &*(lua_touserdata(l, -10003) as *const Roads)
}
unsafe fn index(l: *mut State, r: &Roads) -> Option<u32> {
    if lua_type(l, 1) != 3 { return None; }
    let n = lua_tonumber(l, 1);
    (n.is_finite() && n >= 0. && (n as usize) < r.roads.len()).then_some(n as u32)
}
unsafe fn push(l: *mut State, n: f64) { lua_pushnumber(l, n as f32); }

unsafe extern "C" fn closest(l: *mut State) -> c_int {
    let r = roads(l);
    let p = [lua_tonumber(l,1) as f64, lua_tonumber(l,2) as f64, lua_tonumber(l,3) as f64];
    if !p.iter().all(|v| v.is_finite()) { push(l,0.); push(l,0.); push(l,0.); return 3; }
    let mut best = (f64::INFINITY, 0, 0., 0.);
    for (id, s) in r.around(p[0], p[2], 120.) {
        let (s, across) = r.along(id, s, p);
        let s = s.clamp(0., r.roads[id as usize].long);
        let q = r.at(id, s).0;
        let d = (0..3).map(|i| (p[i]-q[i]).powi(2)).sum::<f64>();
        if d < best.0 { best = (d, id, s, across); }
    }
    push(l, best.1 as f64); push(l,best.2); push(l,best.3); 3
}
unsafe extern "C" fn at(l: *mut State) -> c_int {
    let r = roads(l);
    let Some(id) = index(l,r) else { for _ in 0..6 { push(l,0.); } return 6; };
    let s = (lua_tonumber(l,2) as f64).clamp(0.,r.roads[id as usize].long);
    let (p,d) = r.at(id,s);
    for n in p.into_iter().chain(d) { push(l,n); }
    6
}
unsafe extern "C" fn info(l: *mut State) -> c_int {
    let r = roads(l);
    let Some(id) = index(l,r) else { push(l,0.); push(l,0.); push(l,0.); return 3; };
    let long = r.roads[id as usize].long;
    let lanes = r.lanes(id,long*0.5);
    let width = lanes.iter().map(|x| x.wide).sum::<f64>();
    let driving = lanes.iter().any(|x| x.way == 1 || x.way == 2);
    push(l,long); push(l,width); push(l,driving as u8 as f64); 3
}
unsafe extern "C" fn exits(l: *mut State) -> c_int {
    let r = roads(l);
    let id = index(l,r);
    let end = if lua_tonumber(l,2) == 1. { 1 } else { 0 };
    let links = id.map(|id| r.ways(id,end)).unwrap_or_default();
    lua_createtable(l,links.len() as c_int,0);
    for (i,(id,side)) in links.into_iter().enumerate() {
        lua_createtable(l,0,2);
        push(l,id as f64); lua_setfield(l,-2,b"roadIndex\0".as_ptr() as _);
        let name: &[u8] = if side == 0 { b"Start" } else { b"End" };
        lua_pushlstring(l,name.as_ptr() as _,name.len());
        lua_setfield(l,-2,b"roadEnd\0".as_ptr() as _);
        lua_rawseti(l,-2,i as c_int+1);
    }
    1
}
pub(super) fn install(vm: &mut Missions, roads: &Roads) {
    unsafe {
        for (name, f) in [
            (b"missionRoadClosest\0".as_slice(), closest as unsafe extern "C" fn(*mut State)->c_int),
            (b"missionRoadAt\0".as_slice(), at),
            (b"missionRoadInfo\0".as_slice(), info),
            (b"missionRoadExits\0".as_slice(), exits),
        ] {
            lua_pushlightuserdata(vm.lua,roads as *const Roads as *mut c_void);
            lua_pushcclosure(vm.lua,f,1);
            lua_setfield(vm.lua,-10002,name.as_ptr() as _);
        }
    }
}
