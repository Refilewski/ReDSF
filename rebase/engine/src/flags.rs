//! Switches for starting the window: `ReDSF.exe --go --car 62`. They hold for this start only, none of them changes what the user has set. `ReDSF.exe --help` prints them.
use super::*; use std::sync::OnceLock;

/// Name, what follows it, what it does
pub const ALL: [(&str, &str, &str); 11] = [
    ("--skip-intros", "", "no film of Ubisoft and no legal screen, straight to the menu"),
    ("--go", "", "no intros and no menu: straight into the city. The next three do so too"),
    ("--car", "CAR", "the car, by its number (62) or a part of its name (\"hudson\")"),
    ("--at", "X,Z,HEADING", "the place in the city, in metres, and the way the car points, in degrees"),
    ("--dare", "NUMBER", "begins this dare, for example 402"),
    ("--window", "[WIDTHxHEIGHT]", "in a window, for example 1280x720"),
    ("--fullscreen", "", "over the whole screen"),
    ("--mute", "", "without any sound"),
    ("--host", "IP:PORT", "host direct free play on this local address"),
    ("--join", "IP:PORT", "join direct free play on this address"),
    ("--help", "", "prints this list"),
];
#[derive(Clone, Default, Debug, PartialEq)] pub struct Flags { pub network: Option<dsf::online::Endpoint>, intros_off: bool, go: bool, car: Option<String>, at: Option<[f64; 3]>, dare: Option<u32>, pub show: Option<win::Show>, pub mute: bool }
static NOW: OnceLock<Flags> = OnceLock::new();
pub fn now() -> &'static Flags { NOW.get_or_init(Flags::default) }
pub fn known(x: &str) -> bool { ALL.iter().any(|f| f.0 == x) }
/// Reads the switches and keeps them for this start
pub fn take(a: &[String]) -> Res<()> { let f = Flags::read(a)?; if f.mute { dsf::sound::MUTE.store(true, std::sync::atomic::Ordering::Relaxed); } let _ = NOW.set(f); Ok(()) }
pub fn help() -> String { ALL.iter().fold("ReDSF.exe [switches], for this start only:\n".into(), |t, (name, what, does)| format!("{t}  {:<28}{does}\n", format!("{name} {what}"))) }

impl Flags {
    fn read(a: &[String]) -> Res<Flags> {
        let mut f = Flags::default(); let mut i = 0;
        while i < a.len() {
            let name = a[i].as_str(); let next = a.get(i + 1).filter(|n| !n.starts_with("--")).map(|n| n.as_str()); let need = || next.ok_or_else(|| format!("{name}: {} is missing", ALL.iter().find(|x| x.0 == name).map_or("", |x| x.1))); i += 1;
            match name {
                "--skip-intros" => f.intros_off = true, "--go" => f.go = true, "--mute" => f.mute = true, "--fullscreen" => f.show = Some(win::Show { way: win::Way::Borderless, size: None }),
                "--car" => f.car = Some(need()?.to_lowercase()), "--dare" => f.dare = Some(need()?.parse().map_err(|_| format!("--dare {}: not a number", next.unwrap_or("")))?),
                "--at" => { let v: Vec<f64> = need()?.split(',').map_while(|x| x.trim().parse().ok()).filter(|x: &f64| x.is_finite()).collect(); f.at = Some(v.try_into().map_err(|_| "--at: three numbers, X,Z,HEADING".to_string())?); }
                "--window" => { let size = match next { None => None, Some(n) => Some(n.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).filter(|s: &(i32, i32)| s.0 >= 640 && s.1 >= 360).ok_or_else(|| format!("--window {n}: a size like 1280x720, at least 640x360"))?) }; f.show = Some(win::Show { way: win::Way::Window, size }); }
                _ => {}
            }
        }
        f.network = dsf::online::Endpoint::parse(a)?;
        if f.network.is_some() {
            if f.dare.is_some() || f.car.as_deref().is_some_and(|c| c != "62") ||
                a.iter().any(|x| matches!(x.as_str(), "--vr" | "--resume")) {
                return Err("Direct free play requires car 62, without missions, resume or VR".into());
            }
            f.go = true;
        }
        Ok(f)
    }
    /// Past the menu
    fn goes(&self) -> bool { self.go || self.car.is_some() || self.at.is_some() || self.dare.is_some() }
    pub fn intros(&self) -> bool { !self.intros_off && !self.goes() }
}
impl Game {
    /// What the switches ask for, once everything is loaded
    pub fn flagged(&mut self) -> Res<()> {
        let f = now(); if !f.goes() { return Ok(()); } self.act(Act::Close)?;
        if let Some(c) = &f.car { let id = match c.parse::<u32>() { Ok(n) => self.cars.iter().find(|x| x.id == n), _ => self.cars.iter().find(|x| x.full().to_lowercase().contains(c.as_str())) }.ok_or_else(|| format!("--car {c}: no such car"))?.id; self.choose(id, 0)?; }
        if let Some([x, z, h]) = f.at { self.put([x, 1e4, z], h)?; } if let Some(d) = f.dare { self.start_dare(d)?; }
        dsf::log::note(&format!("the switches: car {}, at {:.0},{:.0}, dare {}", self.id, self.car.pos[0], self.car.pos[2], self.dare_now().unwrap_or(0))); Ok(())
    }
}
#[cfg(test)] mod tests {
    use super::*;
    fn read(t: &str) -> Res<Flags> { Flags::read(&t.split(' ').map(String::from).collect::<Vec<_>>()) }
    #[test] fn switches() {
        assert!(read("").unwrap().intros()); let f = read("--skip-intros --mute").unwrap(); assert!(!f.intros() && !f.goes() && f.mute);
        let f = read("--car Hudson --at -320.2,1947.9,120 --dare 402 --window 1280x720").unwrap(); assert!(f.goes() && !f.intros()); assert_eq!((f.car.as_deref(), f.at, f.dare, f.show), (Some("hudson"), Some([-320.2, 1947.9, 120.]), Some(402), Some(win::Show { way: win::Way::Window, size: Some((1280, 720)) })));
        assert_eq!(read("--window --go").unwrap().show.unwrap().size, None); for bad in ["--car", "--car --go", "--dare x", "--at 1,2", "--at 1,b,3", "--window 10x10", "--window big"] { assert!(read(bad).is_err(), "{bad}"); }
        assert!(read("--host 127.0.0.1:5000").unwrap().goes());
        assert!(read("--join 127.0.0.1:5000 --dare 402").is_err());
        for f in ALL { assert!(known(f.0) && help().contains(f.2)); } assert!(!known("--cars"));
    }
}
