//! ReDSF's functions for scripts in Rust. What there is to read, change and hear of: mod.bat names
#![allow(dead_code)]
mod raw {
    #[link(wasm_import_module = "redsf")]
    extern "C" {
        pub fn get_number(name: *const u8, len: usize) -> f64;
        pub fn get_text(name: *const u8, len: usize, to: *mut u8, room: usize) -> i32;
        pub fn set(name: *const u8, len: usize, values: *const u8, values_len: usize) -> i32;
        pub fn log(text: *const u8, len: usize);
        pub fn keep(name: *const u8, len: usize, value: *const u8, value_len: usize) -> i32;
        pub fn kept(name: *const u8, len: usize, to: *mut u8, room: usize) -> i32;
    }
}
/// NaN: there is nothing of that name
pub fn number(name: &str) -> f64 { unsafe { raw::get_number(name.as_ptr(), name.len()) } }
pub fn text(name: &str) -> Option<String> { read(|to, room| unsafe { raw::get_text(name.as_ptr(), name.len(), to, room) }) }
/// false: there is no such order, or a value is wrong; the log says what
pub fn set(name: &str, values: &[&dyn ToString]) -> bool { let v = values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("\n"); unsafe { raw::set(name.as_ptr(), name.len(), v.as_ptr(), v.len()) == 0 } }
pub fn log(t: &str) { unsafe { raw::log(t.as_ptr(), t.len()) } }
/// Kept from one start to the next
pub fn keep(name: &str, value: &dyn ToString) -> bool { let v = value.to_string(); unsafe { raw::keep(name.as_ptr(), name.len(), v.as_ptr(), v.len()) == 0 } }
pub fn kept(name: &str) -> Option<String> { read(|to, room| unsafe { raw::kept(name.as_ptr(), name.len(), to, room) }) }
fn read(f: impl Fn(*mut u8, usize) -> i32) -> Option<String> { let mut b = vec![0u8; 2048]; let n = f(b.as_mut_ptr(), b.len()); if n < 0 { return None; } b.truncate(n as usize); String::from_utf8(b).ok() }

/// Numbers of the events
pub mod event { pub const KEY: i32 = 0; pub const HIT: i32 = 1; pub const WRECK: i32 = 2; pub const REPAIRED: i32 = 3; pub const CAR: i32 = 4; pub const UP: i32 = 5; pub const DOWN: i32 = 6; pub const CHASE: i32 = 7; pub const ESCAPE: i32 = 8; pub const TOKEN: i32 = 9; pub const MONEY: i32 = 10; pub const AIR: i32 = 11; pub const LANDED: i32 = 12; pub const UI_BUTTON: i32 = 13; pub const UI_ROW: i32 = 14; pub const UI_CLOSED: i32 = 15; pub const UI_OVER: i32 = 16; }
