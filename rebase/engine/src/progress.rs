//! What the player has got: money (the game's willpower), film tokens, garages and cars. Kept in save/progress.txt next to the program; the game's own save is never touched.
//! Places, prices and distances are the game's: collectableprogression.lua, garages/data/data.lua, vehiclestats.lua, activechallengeshotspotinterface.lua. What a token is worth: willpowerrewards.lua.
use crate::math::*;
use std::collections::BTreeSet;

/// So many tokens open a film challenge (collectablesystem.lua)
pub const SET: u32 = 10;
/// The titles of the 13 film challenges, by the number of the game's text, in the order in which the tokens open them (challengeprogression.lua, missioninfo.lua)
const FILMS: [u32; 13] = [214693, 214712, 214714, 214692, 231197, 231200, 214716, 231199, 231198, 245763, 231196, 214718, 214703];
/// What the game's panel says after a token: how many of the next ten, and the numbers of its two texts. "Movie challenge unlock", "Progress..." are what the program itself puts there (0x6D1E60); the tenth token brings the title of its challenge and "Unlocked!"
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Prize { pub n: u32, pub says: [u32; 2] }
impl Prize {
    /// None: all challenges were open before, or there is no token yet
    pub fn after(tokens: u32) -> Option<Prize> { match (tokens / SET, tokens % SET) { (_, 0) if tokens > 0 => Some(Prize { n: SET, says: [*FILMS.get(tokens as usize / SET as usize - 1)?, 245785] }), (_, 0) => None, (_, n) => Some(Prize { n, says: [246418, 245966] }) } }
    pub fn texts() -> impl Iterator<Item = u32> { FILMS.into_iter().chain([245785, 246418, 245966, 221886, 236302]) }
    /// Beyond the original (naymapl, pull request 6): in some languages 246418 has the same words as 236302, as if the challenge were open already; there "Unlock a movie challenge" (221886) stands instead
    pub fn clearer(id: u32, say: impl Fn(u32) -> Option<String>) -> u32 { if id == 246418 && say(id).is_some() && say(id) == say(236302) && say(221886).is_some() { 221886 } else { id } }
}
/// The game's hint while the police are after the player: "HINT", "Lose the cops quickly ..." (updateFreedriveHintText in its scripts)
pub const CHASED: [u32; 2] = [235713, 245238];
/// A film token on the street or on a roof
#[derive(Clone, Copy, Debug)] pub struct Token { pub id: u32, pub at: V3 }
/// A garage: where one drives in, where cars come out and their heading in degrees
#[derive(Clone, Debug)] pub struct Depot { pub id: u32, pub name: String, pub at: V3, pub out: V3, pub heading: f64, pub price: u32 }
/// A car in the game's shop: its price, and the garage that has to be owned first (0: none)
#[derive(Clone, Copy, Debug)] pub struct Offer { pub car: u32, pub price: u32, pub garage: u32 }

pub const WORTH: u32 = 2000; pub const REACH: f64 = 3.5; pub const NEAR: f64 = 100.; // money for a token; metres to pick it up; metres within which the small map shows it
/// abilityprices.lua, ordered by ability ID (2, 3, 5, 6, 7).
pub const UPGRADES: [&[u32]; 5] = [
    &[20000, 75000, 120000], &[40000, 100000, 150000], &[10000, 35000, 200000],
    &[50000, 125000, 500000], &[10000],
];
pub mod service;
pub const DRAW: f64 = 300.; // InteractiveIconsManager, 0x845CA6
pub const INSIDE: f64 = 10.; const EVERY: f64 = 20.; const AGAIN: f64 = 2.; const RENT: f64 = 100.; const TENTH: f64 = 150.; // metres to be in a garage; paid every 20 s, while it may not be paid it looks again every 2 s (garage.pay, 0x7F6C40); a minute: 100 for each garage, 150 for each full tenth of all cars owned, 75 below the first (garage.payForCars, 0x7F6BB0)

#[derive(Clone, Default, Debug, PartialEq)] pub struct Progress { pub story: u32, pub activities: BTreeSet<u32>, pub money: u32, pub tokens: BTreeSet<u32>, pub garages: BTreeSet<u32>, pub cars: BTreeSet<u32>, /* dares that were won: each pays once */ pub dares: BTreeSet<u32>, /* levels bought of `UPGRADES` */ pub bar: [usize; 2], pub extras: [usize; 3], clock: f64 }
impl Progress {
    /// Indices of gadgets 200 (owned) and 251 (for sale) in media::ON_MAP.
    pub fn garage_sign(&self, id: u32) -> usize { if self.garages.contains(&id) { 7 } else { 8 } }
    /// Lines "name numbers"; what is not understood is left out, so a damaged file costs as little as possible
    pub fn read(t: &str) -> Progress {
        let mut p = Progress::default();
        for l in t.lines() { let mut w = l.split_whitespace(); let name = w.next().unwrap_or(""); let mut n = w.filter_map(|x| x.parse::<u32>().ok()); match name { "activities" => p.activities.extend(n), "story" => p.story = n.next().unwrap_or(0), "money" => p.money = n.next().unwrap_or(0), "tokens" => p.tokens.extend(n), "garages" => p.garages.extend(n), "cars" => p.cars.extend(n), "dares" => p.dares.extend(n), "upgrades" => for ((b, x), prices) in p.bar.iter_mut().chain(&mut p.extras).zip(n).zip(UPGRADES) { *b = (x as usize).min(prices.len()); }, _ => {} } }
        p
    }
    pub fn text(&self) -> String { let l = |n: &str, s: &BTreeSet<u32>| s.iter().fold(n.to_string(), |a, x| format!("{a} {x}")); format!("money {}\nstory {}\n{}\n{}\n{}\n{}\n{}\nupgrades {} {} {} {} {}\n", self.money, self.story, l("activities", &self.activities), l("tokens", &self.tokens), l("garages", &self.garages), l("cars", &self.cars), l("dares", &self.dares), self.bar[0], self.bar[1], self.extras[0], self.extras[1], self.extras[2]) }
    /// A new game. plus: money, garages, cars and upgrades stay, tokens and dares are there to be won again
    pub fn again(&self, plus: bool) -> Progress { if plus { Progress { story: 0, activities: BTreeSet::new(), tokens: BTreeSet::new(), dares: BTreeSet::new(), ..self.clone() } } else { Progress::default() } }
    /// Nothing was earned yet; the clock of the rent does not count
    pub fn bare(&self) -> bool { self.text() == Progress::default().text() }
    pub fn won(&mut self, dare: u32, pays: u32) { if self.dares.insert(dare) { self.money = self.money.saturating_add(pays); } }
    /// Tokens the car touched on its way from one picture to the next
    pub fn collect(&mut self, all: &[Token], from: V3, to: V3) -> usize {
        let way = sub(to, from); let long = dot(way, way); let mut n = 0;
        for t in all { if self.tokens.contains(&t.id) { continue; } let part = if long > 0. { clamp(dot(sub(t.at, from), way) / long, 0., 1.) } else { 0. }; if len(sub(t.at, add(from, way, part))) < REACH { self.tokens.insert(t.id); self.money = self.money.saturating_add(WORTH); n += 1; } }
        n
    }
    /// 0x7F6E1E-58: the multiplier stays on the x87 stack for the garages,
    /// then its stored copy multiplies the cars' share.
    pub fn rate(&self, all: usize) -> f64 {
        let tenths = self.cars.len() * 10 / all.max(1);
        let cars = if all == 0 || self.cars.is_empty() { 0. } else if tenths > 0 { tenths as f64 * TENTH } else { TENTH / 2. };
        (self.garages.len() as f64 * RENT + cars) * [1., 1.5, 3., 10.][self.extras[1].min(3)]
    }
    /// collectableability.lua. Keep the existing default radius until level 1 is bought.
    pub fn token_range(&self) -> f64 { match self.extras[0] { 0 => NEAR, 1 => 250., 2 => 500., _ => f64::INFINITY } }
    /// What the garages earn of `all` cars; nothing while `held` (a chase). true: something was paid
    pub fn earn(&mut self, dt: f64, all: usize, held: bool) -> bool { self.clock += dt; if self.clock < EVERY { return false; } if held { self.clock = EVERY - AGAIN; return false; } self.clock -= EVERY; let sum = (self.rate(all) * EVERY / 60.) as u32; self.money = self.money.saturating_add(sum); sum > 0 }
    /// Err: how much is missing
    fn pay(&mut self, price: u32) -> Result<(), u32> { if self.money < price { return Err(price - self.money); } self.money -= price; Ok(()) }
    pub fn buy_garage(&mut self, d: &Depot) -> Result<(), u32> { if self.garages.contains(&d.id) { return Ok(()); } self.pay(d.price)?; self.garages.insert(d.id); Ok(()) }
    pub fn buy_car(&mut self, o: &Offer) -> Result<(), u32> { if self.cars.contains(&o.car) { return Ok(()); } self.pay(o.price)?; self.cars.insert(o.car); Ok(()) }
    pub fn tier(&self, k: usize) -> usize { self.bar.iter().chain(&self.extras).nth(k).copied().unwrap_or(0) }
    /// Free driving has no campaign or dare unlock conditions yet.
    pub fn buy_upgrade(&mut self, k: usize) -> Result<(), u32> {
        let Some(&price) = UPGRADES.get(k).and_then(|p| p.get(self.tier(k))) else { return Ok(()) };
        self.pay(price)?;
        if k < 2 { self.bar[k] += 1; } else { self.extras[k-2] += 1; }
        Ok(())
    }
    /// Is a car in the shop yet
    pub fn offered(&self, o: &Offer) -> bool { if o.garage == 0 { !self.garages.is_empty() } else { self.garages.contains(&o.garage) } }
}
/// 12000 -> 12 000
pub fn money(n: u32) -> String { let s = n.to_string(); s.char_indices().fold(String::new(), |mut a, (i, c)| { if i > 0 && (s.len() - i) % 3 == 0 { a.push('\u{a0}'); } a.push(c); a }) }
/// 12000 -> 12,000, as the game writes it on the screen
pub fn commas(n: u32) -> String { money(n).replace('\u{a0}', ",") }

#[cfg(test)] mod tests {
    use super::*;
    fn token(id: u32, x: f64) -> Token { Token { id, at: [x, 0., 0.] } }
    /// Every tenth token names its own challenge, in every language of the game. Needs the game for the texts
    #[test] fn the_tenth_token_opens_a_film() {
        assert_eq!(Prize::after(0), None); assert_eq!(Prize::after(7), Some(Prize { n: 7, says: [246418, 245966] })); assert_eq!(Prize::after(13).unwrap().n, 3); assert_eq!(Prize::after(10), Some(Prize { n: 10, says: [FILMS[0], 245785] })); assert_eq!(Prize::after(130).unwrap().says[0], FILMS[12]); assert_eq!(Prize::after(140), None);
        let Ok(g) = crate::data::need_game() else { return }; for l in 0..crate::lang::ALL.len() { let all = crate::media::strings(&g, l).unwrap(); for t in Prize::texts() { assert!(all.get(&t).is_some_and(|w| !w.trim().is_empty()), "{}: {t}", crate::lang::ALL[l].0); } let say = |i: u32| all.get(&i).cloned(); let now = Prize::clearer(246418, say); assert_ne!(say(now), say(236302), "{}: open before the tenth token", crate::lang::ALL[l].0); println!("{}: {}", crate::lang::ALL[l].0, if now == 246418 { "as in the original" } else { "clearer" }); } println!("{:?}", { let all = crate::media::strings(&g, 0).unwrap(); FILMS.map(|t| all[&t].clone()) });
    }
    #[test] fn a_token_counts_once_and_also_between_two_pictures() {
        let all = [token(1, 0.), token(2, 50.), token(3, 104.)]; let mut p = Progress::default(); assert_eq!(p.collect(&all, [-100., 0., 0.], [100., 0., 0.]), 2); assert_eq!((p.money, p.tokens.len()), (4000, 2));
        assert_eq!(p.collect(&all, [-100., 0., 0.], [100., 0., 0.]), 0); assert_eq!(p.collect(&all, [100., 0., 0.], [100., 0., 0.]), 0); assert_eq!(p.collect(&all, [101., 0., 0.], [101., 0., 0.]), 1);
    }
    #[test] fn the_file_comes_back() {
        let p = Progress { story: 1, activities: [42].into(), money: 77, tokens: [3, 130].into(), garages: [1].into(), cars: [].into(), dares: [402].into(), bar: [2, 1], extras: [0; 3], clock: 0. }; assert_eq!(Progress::read(&p.text()), p); let q = Progress::read("money x\ntokens 5 y 7\nrubbish\n"); assert_eq!((q.money, q.tokens.len()), (0, 2));
    }
    /// Also after a new start of the program, when the scripts have forgotten it
    #[test] fn a_new_game_forgets_and_plus_keeps_what_was_bought() {
        let p = Progress::read("story 1\nactivities 42\nmoney 500\ntokens 1 2\ngarages 3\ncars 9\ndares 402\nupgrades 1 2 1 1 1"); assert_eq!(p.again(false), Progress::default());
        assert!(!p.bare() && p.again(false).bare() && Progress { clock: 3., ..Default::default() }.bare() && Progress::read("dares 402").again(true).bare());
        assert_eq!(p.again(true), Progress::read("money 500\ngarages 3\ncars 9\nupgrades 1 2 1 1 1"));
    }
    #[test] fn a_dare_pays_once() { let mut p = Progress::default(); p.won(402, 1000); let mut p = Progress::read(&p.text()); p.won(402, 1000); assert_eq!(p.money, 1000); p.won(301, 500); assert_eq!(p.money, 1500); }
    #[test] fn nobody_buys_without_money() {
        let d = Depot { id: 2, name: "A".into(), at: [0.; 3], out: [0.; 3], heading: 0., price: 5000 }; let o = Offer { car: 9, price: 1000, garage: 2 }; let mut p = Progress { money: 4000, ..Default::default() }; assert_eq!(p.buy_garage(&d), Err(1000)); assert!(!p.offered(&o)); p.money = 6500;
        assert_eq!(p.buy_garage(&d), Ok(())); assert_eq!(p.buy_garage(&d), Ok(())); assert!(p.offered(&o)); assert_eq!((p.buy_car(&o), p.money), (Ok(()), 500)); assert!(!p.earn(10., 0, false)); assert!(p.earn(10., 0, false)); assert_eq!(p.money, 533);
    }
    /// 100 a minute for each garage, 150 for each full tenth of the cars, 75 below the first; nothing during a chase, which is looked at again after 2 s
    #[test] fn garage_upgrades_charge_once_persist_and_change_both_shares() {
        let mut p = Progress::read("money 1435000\ngarages 1\ncars 9\nupgrades 0 0");
        for (k, prices) in UPGRADES.iter().enumerate() {
            for _ in *prices { p.buy_upgrade(k).unwrap(); }
            let left = p.money;
            p.buy_upgrade(k).unwrap();
            assert_eq!(p.money, left);
        }
        assert_eq!((p.money,p.extras,p.rate(10)), (0,[3,3,1],2500.));
        assert!(p.token_range().is_infinite());
        for (n,r) in [100.,250.,500.,f64::INFINITY].into_iter().enumerate() {
            let mut q = Progress::default();
            q.extras[0] = n;
            assert_eq!(q.token_range(),r);
        }
        assert_eq!(Progress::read(&p.text()),p);
    }
    #[test] fn garages_pay_for_the_share_of_cars() {
        let mut p = Progress { garages: [1, 2].into(), ..Default::default() }; assert_eq!(p.rate(100), 200.); p.cars = (0..9).collect(); assert_eq!(p.rate(100), 275.); p.cars = (0..10).collect(); assert_eq!(p.rate(100), 350.); p.cars = (0..39).collect(); assert_eq!(p.rate(100), 650.); assert_eq!(p.rate(0), 200.);
        assert!(!p.earn(20., 100, true)); assert_eq!(p.money, 0); assert!(!p.earn(1.9, 100, false)); assert!(p.earn(0.1, 100, false)); assert_eq!(p.money, 216);
    }
    #[test] fn upgrades_are_bought_with_money_and_kept() {
        let mut p = Progress { money: 50000, ..Default::default() }; assert_eq!(p.buy_upgrade(0), Ok(())); assert_eq!((p.money, p.bar), (30000, [1, 0])); assert_eq!(p.buy_upgrade(1), Err(10000)); assert_eq!(p.buy_upgrade(0), Err(45000)); assert_eq!(p.bar, [1, 0]);
        p.money = 300000; assert_eq!((p.buy_upgrade(0), p.buy_upgrade(0), p.buy_upgrade(0)), (Ok(()), Ok(()), Ok(()))); assert_eq!((p.money, p.bar), (105000, [3, 0])); assert_eq!(Progress::read(&p.text()).bar, [3, 0]); assert_eq!(Progress::read("upgrades 9 2").bar, [3, 2]);
    }
    #[test] fn numbers_are_grouped() { assert_eq!([0, 999, 1000, 1234567].map(money), ["0", "999", "1\u{a0}000", "1\u{a0}234\u{a0}567"]); }
}
