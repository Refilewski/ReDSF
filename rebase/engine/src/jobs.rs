//! Work done beside the main thread: reading pieces of the city while driving.
use std::{collections::VecDeque, sync::{atomic::{AtomicUsize, Ordering}, Arc, Condvar, Mutex}, thread};

type Job = Box<dyn FnOnce() + Send>;
/// A few threads that take jobs in order. They live until the program ends.
pub struct Jobs(Arc<(Mutex<VecDeque<Job>>, Condvar)>);
impl Jobs {
    pub fn new(threads: usize) -> Jobs {
        let q: Arc<(Mutex<VecDeque<Job>>, Condvar)> = Arc::default();
        for _ in 0..threads { let q = q.clone(); thread::spawn(move || loop { let job = { let mut l = q.0.lock().unwrap(); loop { match l.pop_front() { Some(j) => break j, None => l = q.1.wait(l).unwrap() } } }; job(); }); }
        Jobs(q)
    }
    pub fn add(&self, job: impl FnOnce() + Send + 'static) { self.0.0.lock().unwrap().push_back(Box::new(job)); self.0.1.notify_one(); }
}

/// Work that may come a little later while the player drives: on a quarter of the cores, at least one, so that the picture and the driver keep the others
pub fn aside(job: impl FnOnce() + Send + 'static) { static ALL: std::sync::OnceLock<Jobs> = std::sync::OnceLock::new(); ALL.get_or_init(|| Jobs::new((cores() / 4).max(1))).add(move || { if !ASIDE.replace(true) { behind(); } job() }); }
/// This thread runs only where a core has nothing more urgent. Without it one core gave the dents whole slices of time: 8 of 3936 pictures over 8 ms in crashes, before none
/// This thread goes before the others, for what has to move evenly while every core is busy
#[cfg(windows)] pub fn ahead() { #[link(name = "kernel32")] unsafe extern "system" { fn GetCurrentThread() -> isize; fn SetThreadPriority(thread: isize, level: i32) -> i32; } unsafe { SetThreadPriority(GetCurrentThread(), 2); } }
#[cfg(not(windows))] pub fn ahead() {}
#[cfg(windows)] fn behind() { #[link(name = "kernel32")] unsafe extern "system" { fn GetCurrentThread() -> isize; fn SetThreadPriority(thread: isize, level: i32) -> i32; } unsafe { SetThreadPriority(GetCurrentThread(), -2); } }
#[cfg(not(windows))] fn behind() {}
thread_local! { static ASIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn cores() -> usize { thread::available_parallelism().map_or(4, |n| n.get()) }
/// f(0), f(1), … on all processor cores, results in order. Within `aside` on that one thread only
pub fn all<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if ASIDE.get() { return (0..n).map(f).collect(); } let next = AtomicUsize::new(0); let done = Mutex::new(Vec::with_capacity(n));
    thread::scope(|s| for _ in 0..cores().min(n) { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n { break; } let x = f(i); done.lock().unwrap().push((i, x)); }); });
    let mut done = done.into_inner().unwrap(); done.sort_by_key(|q| q.0); done.into_iter().map(|q| q.1).collect()
}
#[cfg(test)] mod tests {
    use super::*;
    /// A blow must not take every core from the picture (a player's 40 to 50 fps in collisions)
    #[test] fn work_aside_leaves_the_cores_alone() {
        let who = |n| all(n, |_| { thread::sleep(std::time::Duration::from_millis(2)); thread::current().id() }); let (send, back) = std::sync::mpsc::channel();
        for _ in 0..40 { let send = send.clone(); aside(move || { let _ = send.send((thread::current().id(), who(8))); }); } drop(send); let mut seen = vec![];
        for (own, parts) in back { assert!(parts.iter().all(|p| *p == own)); if !seen.contains(&own) { seen.push(own); } } assert!(!seen.is_empty() && seen.len() <= (cores() / 4).max(1)); assert_eq!(all(5, |i| i * 2), [0, 2, 4, 6, 8]);
    }
}
