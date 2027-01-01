//! Both menu styles use the same commands and the same purchase checks.
use super::*;
pub(super) mod noise;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GaragePage { Order(usize), Bought(usize), Buy, Inside, Jump, Upgrades, Challenges, Makes, Cars(usize) }
impl GaragePage {
    pub fn title(self) -> &'static str {
        match self { Self::Order(_) => "Confirm purchase", Self::Bought(_) => "New vehicle", Self::Buy => "Buy garage", Self::Inside => "Garage", Self::Jump => "Jump to garage",
            Self::Makes | Self::Cars(_) => "Vehicles", Self::Upgrades => "Upgrades", Self::Challenges => "Challenges" }
    }
    pub(super) fn rows(self, g: &Game) -> Vec<Row> {
        let q = &g.goals.got;
        match self {
            Self::Order(i) => {
                let Some(order) = order(g,i) else { return vec![row("Back","",Act::StoreBack)] };
                let mut rows = vec![info(&order.name,&money(order.price)),info("Money",&money(q.money))];
                if order.price <= q.money { rows.push(row("Buy",&money(order.price),Act::Offer(i))); }
                else { rows.push(info("More needed",&money(order.price-q.money))); }
                rows.push(row("Back","",Act::StoreBack));
                rows
            }
            Self::Bought(i) => vec![row("Drive now","",Act::Offer(i)),row("Back","",Act::StoreBack)],
            Self::Buy => {
                let Some(v) = g.goals.visit else { return vec![row("Back", "", Act::Close)] };
                let d = &g.media.depots[v.index];
                let price = money(d.price);
                let mut rows = vec![info(&data::plain(&d.name), &price), info("Money", &money(q.money))];
                if d.price <= q.money { rows.push(row("Buy garage", &price, Act::Depot(v.index))); }
                else { rows.push(info("More needed", &money(d.price - q.money))); }
                rows.push(row("Back", "", Act::Close));
                rows
            }
            Self::Inside => vec![
                row("Vehicles", &g.name(), Act::Go(Page::Garage(Self::Makes))),
                row("Upgrades", &money(q.money), Act::Go(Page::Garage(Self::Upgrades))),
                row("Challenges", "", Act::Go(Page::Garage(Self::Challenges))),
                row("Exit garage", "", Act::Close),
            ],
            Self::Jump => g.media.depots.iter().enumerate().map(|(i,d)| {
                let name = data::plain(&d.name);
                if q.garages.contains(&d.id) { row(&name, "Yours", Act::Depot(i)) }
                else { info(&name, &money(d.price)) }
            }).collect(),
            Self::Upgrades => upgrades(g),
            Self::Makes => makes_for_sale(g).into_iter().enumerate().map(|(i,(make,cars))|
                row(&make, &cars.len().to_string(), Act::Go(Page::Garage(Self::Cars(i))))).collect(),
            Self::Cars(make) => makes_for_sale(g).get(make).map(|(_,cars)| cars.iter().map(|&i| {
                let o = &g.media.offers[i];
                let l = &g.media.labels[&o.car];
                row(&format!("{} {}",l.model,l.year), &if q.cars.contains(&o.car) { "Yours".into() } else { money(o.price) }, offer(g,i))
            }).collect()).unwrap_or_default(),
            Self::Challenges => vec![info("Challenges", "Not available yet")],
        }
    }
}

impl Menu {
    pub fn visit(&mut self, page: GaragePage) {
        self.show(Page::Garage(page));
        self.before.clear();
        self.at = if page == GaragePage::Buy { 2 } else { 0 };
        self.last = (self.page, self.at);
    }
}

use dsf::scenes::garage::{Display, Screen, Store, Order};

pub(super) fn offer(g: &Game, i: usize) -> Act {
    if g.media.offers.get(i).is_some_and(|o|g.goals.got.cars.contains(&o.car)) { Act::Offer(i) }
    else { Act::Go(Page::Garage(GaragePage::Order(i))) }
}

fn order(g: &Game, i: usize) -> Option<Order> {
    if let Some(o) = g.media.offers.get(i) {
        let l = g.media.labels.get(&o.car)?;
        return Some(Order { name:format!("{} {}",l.make,l.model), price:o.price, upgrade:None });
    }
    let k = i-g.media.offers.len();
    let price = *dsf::progress::UPGRADES.get(k)?.get(g.goals.got.tier(k))?;
    Some(Order { name:LABELS.get(k)?.to_string(), price, upgrade:Some(k) })
}

impl Menu {
    /// A button did it and has sounded already
    pub fn store_back(&mut self) { self.back(); self.last = (self.page, self.at); }
    pub fn finish_order(&mut self) {
        if matches!(self.page,Page::Garage(GaragePage::Bought(_))) { self.store_back(); }
    }
    pub fn purchased(&mut self, i: usize) {
        self.page = Page::Garage(GaragePage::Bought(i));
        self.at = 0;
        self.last = (self.page, self.at);
    }
}

const LABELS: [&str;5] = ["Size of the bar","Filling of the bar","Token finder","Income multiplier","Thrill Cam"];

pub(super) fn upgrades(g: &Game) -> Vec<Row> {
    let q = &g.goals.got;
    LABELS.iter().enumerate().map(|(k,label)| {
        let n = q.tier(k);
        let prices = dsf::progress::UPGRADES[k];
        if k == 4 { return info(label,"Not available yet"); }
        match prices.get(n) {
            Some(&price) => row(label,&format!("{n}/{}    {}",prices.len(),money(price)), offer(g,g.media.offers.len()+k)),
            None => info(label,"Yours"),
        }
    }).collect()
}

fn makes_for_sale(g: &Game) -> Vec<(String, Vec<usize>)> {
    let mut groups = std::collections::BTreeMap::<String,Vec<usize>>::new();
    let got = &g.goals.got;
    for (i,o) in g.media.offers.iter().enumerate() {
        if !got.cars.contains(&o.car) && !got.offered(o) { continue; }
        if let Some(l) = g.media.labels.get(&o.car) {
            groups.entry(l.make.clone()).or_default().push(i);
        }
    }
    groups.into_iter().collect()
}

impl Menu {
    pub(super) fn garage_screen(&self) -> Option<Screen> {
        if !self.original || !self.open || self.failed_store == Some(self.page) { return None; }
        Some(match self.page {
            Page::Garage(GaragePage::Inside) => Screen::Inside,
            Page::Garage(GaragePage::Buy | GaragePage::Order(_)) => Screen::Buy,
            Page::Garage(GaragePage::Bought(_)) => Screen::Bought,
            Page::Garage(GaragePage::Challenges) => Screen::Challenges,
            Page::Garage(GaragePage::Jump) => Screen::Jump,
            Page::Garage(GaragePage::Makes) => Screen::Makes,
            Page::Garage(GaragePage::Upgrades) => Screen::Upgrades,
            Page::Shop | Page::Garage(GaragePage::Cars(_)) => Screen::Cars,
            _ => return None,
        })
    }
    pub(super) fn active_store(&self) -> Option<&Store> {
        self.store.as_deref().filter(|s| Some(s.screen) == self.garage_screen())
    }
}

impl Game {
    pub fn prepare_garage(&mut self, dt: f64) {
        self.garage_air(dt);
        let Some(screen) = self.menu.garage_screen() else { return };
        let Some(depot) = self.media.depots.get(if screen == Screen::Jump { self.menu.at } else { self.goals.visit.map_or(0, |v| v.index) }) else {
            self.menu.failed_store = Some(self.menu.page);
            return;
        };
        if matches!(screen,Screen::Inside|Screen::Jump) {
            if let Err(e) = self.hud.garage_map(depot.at) { dsf::log::note(&e); }
        }
        let cars = match screen {
            Screen::Bought => match self.menu.page {
                Page::Garage(GaragePage::Bought(i)) => self.media.offers.get(i).map(|o|vec![o.car]).unwrap_or_default(),
                _ => vec![],
            },
            Screen::Makes => makes_for_sale(self).iter().map(|(_,cars)| self.media.offers[cars[0]].car).collect(),
            Screen::Cars => self.menu.rows(self).iter().filter_map(|r| match r.enter {
                Act::Offer(i) | Act::Go(Page::Garage(GaragePage::Order(i))) => self.media.offers.get(i).map(|o|o.car), _ => None,
            }).collect(),
            _ => vec![],
        };
        let sale = match self.menu.page {
            Page::Garage(GaragePage::Order(i) | GaragePage::Bought(i)) => order(self,i), _ => None,
        };
        let display = Display { order:sale, screen, depot, media: &self.media, car: self.above.is_none().then_some(self.id),
            got: &self.goals.got, at: self.menu.at, cars };
        let result = (|| {
            if self.menu.active_store().is_none() {
                self.menu.store = Some(Box::new(Store::read(&data::need_game()?,screen)?));
            }
            self.menu.store.as_mut().unwrap().ready(&display,if dt == 0. && !self.goals.kept { 2. } else { dt })
        })();
        if let Err(e) = result {
            dsf::log::note(&format!("Garage page {screen:?}: {e}"));
            self.menu.failed_store = Some(self.menu.page);
        }
    }

    /// --shot only. No profile writes. A second argument sets the distance to the marker.
    pub fn shot_garage(&mut self, spec: &str) -> Result<(),String> {
        let mut parts = spec.split(',');
        let id = parts.next().and_then(|n|n.parse::<u32>().ok()).ok_or("--garage: ID[,distance[,sale]]")?;
        let distance = parts.next().unwrap_or("18").parse::<f64>().map_err(|_|"--garage: distance")?;
        let (index,d) = self.media.depots.iter().enumerate().find(|(_,d)|d.id==id).ok_or("--garage: unknown ID")?;
        let mode = parts.next();
        let sale = mode==Some("sale");
        self.goals.got.money = 100000;
        if !sale { self.goals.got.garages.insert(id); }
        self.goals.visit = Some(crate::goals::visit::Visit { index, from_shift:false, buying:sale });
        let at = d.at;
        self.put([at[0],at[1],at[2]-distance],0.)?;
        if mode == Some("exit") {
            self.close_garage(false)?;
            let seconds = parts.next().unwrap_or("2").parse().map_err(|_|"--garage: seconds")?;
            self.seek_departure(seconds)?;
        }
        Ok(())
    }
}
