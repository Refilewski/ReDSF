//! A Lua 5.1 of its own for the game's compiled scripts: numbers are 32-bit floats, as in them. The mods' Lua (mlua with Luau) cannot load such bytecode, and one program cannot have mlua with both.
//! The only unsafe code of the missions is here and in bridge.c; what may cross between the two is written at its top. Nothing of Lua's stack is seen in Rust.
use super::world::Queries;
use crate::pack::Res;
use std::{ffi::{c_char, c_int, c_void, CString}, panic::{catch_unwind, AssertUnwindSafe}, ptr::{null, NonNull}, rc::Rc};

#[derive(Clone, Debug, PartialEq)] pub enum Value { Nil, Bool(bool), Number(f64), Text(String), List(Vec<Value>) }
impl Value {
    pub fn number(&self) -> Option<f64> { match self { Value::Number(n) => Some(*n), _ => None } }
    pub fn text(&self) -> Option<&str> { match self { Value::Text(s) => Some(s), _ => None } }
    pub fn yes(&self) -> bool { *self == Value::Bool(true) }
    pub fn list(&self) -> &[Value] { match self { Value::List(l) => l, _ => &[] } }
}
impl From<f64> for Value { fn from(n: f64) -> Value { Value::Number(n) } }
impl From<bool> for Value { fn from(b: bool) -> Value { Value::Bool(b) } }
impl From<&str> for Value { fn from(s: &str) -> Value { Value::Text(s.into()) } }

enum State {}
#[repr(C)] struct Arg { kind: c_int, number: f32, bytes: *const u8, length: usize }
// the same numbers as the enum in bridge.c
const NIL: c_int = 0; const BOOLEAN: c_int = 1; const NUMBER: c_int = 2; const STRING: c_int = 3; const OPEN: c_int = 4; const CLOSE: c_int = 5; const ERROR: c_int = 6;
extern "C" {
    fn redsf51_open(world: *const c_void) -> *mut State;
    fn redsf51_close(l: *mut State);
    fn redsf51_keep(l: *mut State, key: *const c_char, bytes: *const u8, length: usize, out: *mut c_void) -> c_int;
    fn redsf51_run(l: *mut State, name: *const c_char, code: *const u8, length: usize, args: *const Arg, count: c_int, out: *mut c_void) -> c_int;
}

/// Builds one answer out of the pieces that bridge.c gives
#[derive(Default)] struct Answer { open: Vec<Vec<Value>>, done: Option<Value>, error: Option<String> }
impl Answer {
    fn take(&mut self, kind: c_int, number: f32, text: &[u8]) -> bool {
        let words = || String::from_utf8_lossy(text).into_owned();
        let v = match kind {
            NIL => Value::Nil, BOOLEAN => Value::Bool(number != 0.), NUMBER => Value::Number(number as f64), STRING => Value::Text(words()),
            OPEN => { self.open.push(vec![]); return true; }
            CLOSE => match self.open.pop() { Some(l) => Value::List(l), None => return false },
            ERROR => { self.error = Some(if text.is_empty() { "an error of Lua without words".into() } else { words() }); return true; }
            _ => return false,
        };
        match self.open.last_mut() { Some(l) => l.push(v), None => self.done = Some(v) } true
    }
}
/// A panic ends here: bridge.c hears that it failed. The payload is not dropped, its own Drop could panic again
fn contained<T>(failed: T, f: impl FnOnce() -> T) -> T { catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| { std::mem::forget(p); failed }) }

// SAFETY: called only by bridge.c while `Vm::run` or `Vm::keep` waits for it, with the Answer that they gave; bytes are length long, or null.
#[no_mangle] unsafe extern "C" fn redsf51_take(out: *mut c_void, kind: c_int, number: f32, bytes: *const u8, length: usize) -> c_int {
    contained(1, || { let text = if bytes.is_null() { &[][..] } else { std::slice::from_raw_parts(bytes, length) }; !(*(out as *mut Answer)).take(kind, number, text) as c_int })
}
// SAFETY: called only by bridge.c with the Queries that the Vm holds until after lua_close, seven numbers in and a buffer of `room` numbers.
#[no_mangle] unsafe extern "C" fn redsf51_query(world: *const c_void, ask: c_int, args: *const [f32; 7], out: *mut f32, room: c_int) -> c_int {
    contained(-1, || (*(world as *const Queries)).answer(ask, &*args, std::slice::from_raw_parts_mut(out, room.max(0) as usize)).map_or(-1, |n| n as c_int))
}

/// Not Send: Lua and the Rc stay on one thread
pub struct Vm { l: NonNull<State>, /* kept until after lua_close: the functions of bridge.c point at it */ _world: Rc<Queries> }
impl Drop for Vm { fn drop(&mut self) { unsafe { redsf51_close(self.l.as_ptr()) } } }
impl Vm {
    pub fn new(world: Queries) -> Res<Vm> { let world = Rc::new(world); let l = NonNull::new(unsafe { redsf51_open(Rc::as_ptr(&world).cast()) }).ok_or("the Lua of the missions did not start")?; Ok(Vm { l, _world: world }) }
    /// Puts a compiled script into the table missionChunks
    pub fn keep(&mut self, key: &str, bytes: &[u8]) -> Res<()> {
        let key = CString::new(key).map_err(|e| e.to_string())?; let mut a = Answer::default();
        let bad = unsafe { redsf51_keep(self.l.as_ptr(), key.as_ptr(), bytes.as_ptr(), bytes.len(), (&raw mut a).cast()) }; if bad == 0 { Ok(()) } else { Err(a.error.unwrap_or_default()) }
    }
    /// Runs a text or a compiled chunk
    pub fn run(&mut self, code: &[u8], name: &str) -> Res<Value> { self.go(name, Some(code), &[]) }
    /// Calls a global function and returns its first result
    pub fn call(&mut self, name: &str, args: &[Value]) -> Res<Value> { self.go(name, None, args) }
    fn go(&mut self, name: &str, code: Option<&[u8]>, args: &[Value]) -> Res<Value> {
        let c = CString::new(name).map_err(|e| e.to_string())?; let mut a = Answer::default();
        let args: Vec<Arg> = args.iter().map(|v| { let (kind, number, text) = match v { Value::Nil => (NIL, 0., ""), Value::Bool(b) => (BOOLEAN, *b as u8 as f32, ""), Value::Number(n) => (NUMBER, *n as f32, ""), Value::Text(s) => (STRING, 0., s.as_str()), Value::List(_) => return Err(format!("{name}: lists are only for answers")) }; Ok(Arg { kind, number, bytes: text.as_ptr(), length: text.len() }) }).collect::<Res<_>>()?;
        // SAFETY: every pointer lives until the call is over, and bridge.c keeps none of them
        let bad = unsafe { redsf51_run(self.l.as_ptr(), c.as_ptr(), code.map_or(null(), <[u8]>::as_ptr), code.map_or(0, <[u8]>::len), args.as_ptr(), args.len() as c_int, (&raw mut a).cast()) };
        if bad == 0 { a.done.ok_or_else(|| format!("{name}: no answer")) } else { Err(a.error.unwrap_or_else(|| format!("{name}: failed"))) }
    }
}

#[cfg(test)] mod tests {
    use super::*; use crate::collision::World; use std::sync::Arc;
    fn bare() -> Vm { Vm::new(Queries::default()).unwrap() }
    #[test] fn values_go_there_and_back() {
        let mut m = bare(); m.run(b"function f(a, b, c, d) return {a, b, {c, 'x\\0y'}, d == nil} end", "f").unwrap();
        assert_eq!(m.call("f", &[1.5.into(), true.into(), "za\u{17c}".into(), Value::Nil]).unwrap(), Value::List(vec![1.5.into(), true.into(), Value::List(vec!["za\u{17c}".into(), "x\0y".into()]), true.into()]));
        assert_eq!(m.run(b"return 7", "seven").unwrap(), 7f64.into()); assert_eq!(m.run(b"", "nothing").unwrap(), Value::Nil);
    }
    /// Errors of every kind, many times over: each is told, none is left on the stack, and the Lua goes on working
    #[test] fn errors_come_back_and_leave_nothing() {
        let mut m = bare(); m.run(b"function bad() error('broken') end function odd() error({}) end function no() return {print} end function deep() local t = {} local r = t for i = 1, 20 do t[1] = {} t = t[1] end return r end function endless() return endless() + 1 end", "bad").unwrap();
        for _ in 0..300 { for (f, says) in [("bad", "broken"), ("odd", "without words"), ("no", "a function in an answer"), ("deep", "nested too deeply"), ("missing", "no function missing"), ("endless", "overflow")] { let e = m.call(f, &[]).unwrap_err(); assert!(e.contains(says), "{f}: {e}"); } assert!(m.run(b"return +", "syntax").unwrap_err().contains("syntax")); }
        m.run(b"setmetatable(_G, {__index = function() error('no such name') end})", "index").unwrap(); assert!(m.call("anything", &[]).unwrap_err().contains("no such name")); assert_eq!(m.run(b"return 1", "one").unwrap(), 1f64.into());
    }
    #[test] fn files_and_libraries_are_shut() { bare().run(b"assert(not io and not os and not require and not loadfile and not dofile and not loadlib and not package.loadlib and not package.loaders and not package.loaded.io)", "shut").unwrap(); }
    /// A saved function asks the world of now, and a panic of ours does not run through Lua
    #[test] fn the_world_is_asked_and_panics_stay_here() {
        let mut m = bare(); let plate = |h: f64| { let w = World::new(vec![]); w.plate.set(h).unwrap(); Arc::new(w) }; m._world.attach(plate(0.));
        assert_eq!(m.run(b"saved = missionLineCheck; return select(2, saved(0,10,0, 0,-1,0, 20))", "ray").unwrap(), 10f64.into()); m._world.attach(plate(4.)); assert_eq!(m.run(b"return select(2, saved(0,10,0, 0,-1,0, 20))", "ray").unwrap(), 6f64.into());
        let world = m._world.clone(); let held = world.hold(); assert!(m.run(b"saved(0,10,0, 0,-1,0, 20)", "panic").unwrap_err().contains("could not answer")); drop(held);
        assert_eq!(m.run(b"assert(#missionRoadExits(-1, 0) == 0); assert(#missionRoadExits('1', 0) == 0); return select(2, saved(0,10,0, 0,-1,0, 20))", "after").unwrap(), 6f64.into());
    }
}
