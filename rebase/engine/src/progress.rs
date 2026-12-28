//! What the player has got: money (the game's willpower), film tokens, garages and cars. Kept in progress.txt next to the program; the game's own save is never touched.
//! Places, prices and distances are the game's: collectableprogression.lua, garages/data/data.lua, vehiclestats.lua, activechallengeshotspotinterface.lua. What a token is worth: willpowerrewards.lua.
use crate::math::*;
use std::collections::BTreeSet;

/// So many tokens open one of the game's film challenges (preloadprogressionfunctions.lua); the panel counts to it
pub const SET: u32 = 10;
/// A film token on the street or on a roof
#[derive(Clone, Copy, Debug)] pub struct Token { pub id: u32, pub at: V3 }
/// A garage: where one drives in, where cars come out and their heading in degrees
#[derive(Clone, Debug)] pub struct Depot { pub id: u32, pub name: String, pub at: V3, pub out: V3, pub heading: f64, pub price: u32 }
/// A car in the game's shop: its price, and the garage that has to be owned first (0: none)
#[derive(Clone, Copy, Debug)] pub struct Offer { pub car: u32, pub price: u32, pub garage: u32 }

pub const WORTH: u32 = 2000; pub const REACH: f64 = 3.5; pub const NEAR: f64 = 250.; // money for a token; metres to pick it up; metres within which the small map shows it
pub const INSIDE: f64 = 10.; const EVERY: f64 = 20.; const RENT: f64 = 100.; // metres to be in a garage; every garage earns 100 a minute, paid every 20 s

#[derive(Clone, Default, Debug, PartialEq)] pub struct Progress { pub money: u32, pub tokens: BTreeSet<u32>, pub garages: BTreeSet<u32>, pub cars: BTreeSet<u32>, /* has the player seen the first hints */ pub told: bool, clock: f64 }
impl Progress {
    /// Lines "name numbers"; what is not understood is left out, so a damaged file costs as little as possible
    pub fn read(t: &str) -> Progress {
        let mut p = Progress::default();
        for l in t.lines() { let mut w = l.split_whitespace(); let name = w.next().unwrap_or(""); let mut n = w.filter_map(|x| x.parse::<u32>().ok()); match name { "money" => p.money = n.next().unwrap_or(0), "tokens" => p.tokens.extend(n), "garages" => p.garages.extend(n), "cars" => p.cars.extend(n), "told" => p.told = n.next() == Some(1), _ => {} } }
        p
    }
    /// How many tokens of the set of ten that is being filled; the last one fills it
    pub fn in_set(&self) -> u32 { match self.tokens.len() as u32 % SET { 0 if !self.tokens.is_empty() => SET, n => n } }
    pub fn text(&self) -> String { let l = |n: &str, s: &BTreeSet<u32>| s.iter().fold(n.to_string(), |a, x| format!("{a} {x}")); format!("money {}\n{}\n{}\n{}\ntold {}\n", self.money, l("tokens", &self.tokens), l("garages", &self.garages), l("cars", &self.cars), self.told as u8) }
    /// Tokens the car touched on its way from one picture to the next
    pub fn collect(&mut self, all: &[Token], from: V3, to: V3) -> usize {
        let way = sub(to, from); let long = dot(way, way); let mut n = 0;
        for t in all { if self.tokens.contains(&t.id) { continue; } let part = if long > 0. { clamp(dot(sub(t.at, from), way) / long, 0., 1.) } else { 0. }; if len(sub(t.at, add(from, way, part))) < REACH { self.tokens.insert(t.id); self.money = self.money.saturating_add(WORTH); n += 1; } }
        n
    }
    /// What the garages earn. true: something was paid
    pub fn earn(&mut self, dt: f64) -> bool { self.clock += dt; if self.clock < EVERY { return false; } self.clock -= EVERY; let sum = (self.garages.len() as f64 * RENT * EVERY / 60.) as u32; self.money = self.money.saturating_add(sum); sum > 0 }
    /// Err: how much is missing
    fn pay(&mut self, price: u32) -> Result<(), u32> { if self.money < price { return Err(price - self.money); } self.money -= price; Ok(()) }
    pub fn buy_garage(&mut self, d: &Depot) -> Result<(), u32> { if self.garages.contains(&d.id) { return Ok(()); } self.pay(d.price)?; self.garages.insert(d.id); Ok(()) }
    pub fn buy_car(&mut self, o: &Offer) -> Result<(), u32> { if self.cars.contains(&o.car) { return Ok(()); } self.pay(o.price)?; self.cars.insert(o.car); Ok(()) }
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
    #[test] fn ten_tokens_are_a_set() { let of = |n: u32| Progress { tokens: (0..n).collect(), ..Progress::default() }.in_set(); assert_eq!([0, 1, 9, 10, 11, 130].map(of), [0, 1, 9, 10, 1, 10]); }
    #[test] fn a_token_counts_once_and_also_between_two_pictures() {
        let all = [token(1, 0.), token(2, 50.), token(3, 104.)]; let mut p = Progress::default(); assert_eq!(p.collect(&all, [-100., 0., 0.], [100., 0., 0.]), 2); assert_eq!((p.money, p.tokens.len()), (4000, 2));
        assert_eq!(p.collect(&all, [-100., 0., 0.], [100., 0., 0.]), 0); assert_eq!(p.collect(&all, [100., 0., 0.], [100., 0., 0.]), 0); assert_eq!(p.collect(&all, [101., 0., 0.], [101., 0., 0.]), 1);
    }
    #[test] fn the_file_comes_back() {
        let p = Progress { money: 77, tokens: [3, 130].into(), garages: [1].into(), cars: [].into(), told: true, clock: 0. }; assert_eq!(Progress::read(&p.text()), p); let q = Progress::read("money x\ntokens 5 y 7\nrubbish\n"); assert_eq!((q.money, q.tokens.len()), (0, 2));
    }
    #[test] fn nobody_buys_without_money() {
        let d = Depot { id: 2, name: "A".into(), at: [0.; 3], out: [0.; 3], heading: 0., price: 5000 }; let o = Offer { car: 9, price: 1000, garage: 2 }; let mut p = Progress { money: 4000, ..Default::default() }; assert_eq!(p.buy_garage(&d), Err(1000)); assert!(!p.offered(&o)); p.money = 6500;
        assert_eq!(p.buy_garage(&d), Ok(())); assert_eq!(p.buy_garage(&d), Ok(())); assert!(p.offered(&o)); assert_eq!((p.buy_car(&o), p.money), (Ok(()), 500)); assert!(!p.earn(10.)); assert!(p.earn(10.)); assert_eq!(p.money, 533);
    }
    #[test] fn numbers_are_grouped() { assert_eq!([0, 999, 1000, 1234567].map(money), ["0", "999", "1\u{a0}000", "1\u{a0}234\u{a0}567"]); }
}
