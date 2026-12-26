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

fn cores() -> usize { thread::available_parallelism().map_or(4, |n| n.get()) }
/// f(0), f(1), … on all processor cores, results in order
pub fn all<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0); let done = Mutex::new(Vec::with_capacity(n));
    thread::scope(|s| for _ in 0..cores().min(n) { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n { break; } let x = f(i); done.lock().unwrap().push((i, x)); }); });
    let mut done = done.into_inner().unwrap(); done.sort_by_key(|q| q.0); done.into_iter().map(|q| q.1).collect()
}
