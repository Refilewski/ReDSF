//! What the start reads and works out without the graphics card. It begins before the film of Ubisoft, so that only the rest is left for the loading screen.
use super::*; use dsf::map::Map; use std::thread::{spawn, JoinHandle};
type Later<T> = JoinHandle<Res<T>>;
/// The streets: roads, every kind of car in the traffic, the people, Tanner
pub struct Streets { pub roads: Later<Roads>, pub cars: Vec<(u32, Later<Car>)>, pub figures: Later<Vec<Figure>>, pub tanner: Later<Figure> }
pub struct Ahead { pub garage: Later<Arc<Garage>>, pub media: Later<Media>, pub map: Later<(Arc<Map>, Later<World>, Later<Vec<bool>>)>, pub page: Later<dsf::scenes::Page>, pub shaders: Later<()> }
impl Ahead {
    pub fn new(game: &Path) -> Ahead {
        let own = || game.to_path_buf(); let (a, b, c, d) = (own(), own(), own(), own());
        Ahead { shaders: spawn(|| { let t = Instant::now(); render::warm(); dsf::log::note(&format!("the shaders are ready after {:.1} s", t.elapsed().as_secs_f64())); Ok(()) }), garage: spawn(move || data::garage(&a).map(Arc::new)), media: spawn(move || Media::load(&b)), page: spawn(move || dsf::scenes::Page::read(&d, "SinglePlayer", "Master", "Master")),
            map: spawn(move || { let map = Arc::new(data::map(&c)?); let (m, n) = (map.clone(), map.clone()); Ok((map, spawn(move || m.collision(|_| true).map(World::new)), spawn(move || n.sea()))) }) }
    }
}
impl Streets {
    pub fn new(game: &Path, garage: &Arc<Garage>) -> Streets {
        let own = || game.to_path_buf(); let (a, b, c) = (own(), own(), own());
        Streets { roads: spawn(move || Roads::read(&a)), figures: spawn(move || people::figures(&b, 40)), tanner: spawn(move || people::tanner(&c)), cars: traffic::MODELS.into_iter().chain(traffic::COPS).map(|id| { let g = garage.clone(); (id, spawn(move || g.load(id, 0))) }).collect() }
    }
}
/// The result of a thread; tell is asked again and again until it is there, so that the loading screen goes on moving
pub fn wait<T>(h: Later<T>, tell: &dyn Fn()) -> Res<T> { while !h.is_finished() { tell(); std::thread::sleep(std::time::Duration::from_millis(2)); } h.join().map_err(|_| "a part of the game could not be read".to_string())? }
