//! TakeARide in Install/menusmaster.sp (SDFD at 0x22e020).
//! The purchase prompt belongs to Permanent/ErrorMessages, outside the shop.
use super::*;
use crate::progress::{money, Depot, Progress, UPGRADES};
mod cards;
const STREET_MAP: u64 = u64::MAX - 1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen { Bought, Challenges, Buy, Inside, Jump, Upgrades, Makes, Cars }
impl Screen {
    fn page(self) -> &'static str {
        match self {
            Self::Bought => "afterBuyPopUp", Self::Challenges => "CategorySelect_Challenges",
            Self::Buy => "Garage_Message", Self::Inside => "InGarage", Self::Jump => "JumpToGarage",
            Self::Upgrades => "CategorySelect_Abilities", Self::Makes => "CategorySelect_Vehicles", Self::Cars => "ItemBrowser",
        }
    }
}

pub struct Order { pub name: String, pub price: u32, pub upgrade: Option<usize> }

const ABILITIES: [u32;5] = [243999,244004,244001,244002,244003];
pub struct Display<'a> {
    pub order: Option<Order>,
    pub screen: Screen,
    pub depot: &'a Depot,
    pub got: &'a Progress,
    pub car: Option<u32>,
    pub media: &'a media::Media,
    pub at: usize,
    pub cars: Vec<u32>, // one per make on Makes, one per offer on Cars
}

struct Layer { stage: Stage, sheet: Sheet }
impl Layer {
    fn read(book: &Book, name: &str) -> Res<Self> {
        let mut stage = Stage::new(book.page(name)?);
        if !stage.has("Main") { return Err(format!("no Main on {name}")); }
        stage.play("Main");
        Ok(Self { stage, sheet: Sheet::default() })
    }
    fn prepare(&mut self, dt: f64) {
        self.stage.step(dt);
        self.sheet = self.stage.sheet();
    }
}

pub struct Store {
    pub screen: Screen,
    back: Layer,
    page: Layer,
    front: Option<Layer>,
    cards: Option<cards::Cards>,
    deck: Sheet,
    previous: Option<usize>,
    targets: Vec<(usize, String)>,
    words: HashMap<u32,String>,
}

impl Store {
    pub fn read(game: &Path, screen: Screen) -> Res<Self> {
        guarded("Garage pages", || {
            let book = if screen == Screen::Buy { Book::open(game,"Permanent","ErrorMessages")? }
                else { Book::open(game,"TakeARide","TakeARide")? };
            let address = book.address(screen.page())?;
            let linked = |offset| book.block.text(book.block.ptr(address+offset));
            let back = Layer::read(&book, &linked(0x40))?;
            let front = if linked(0x48).is_empty() { None } else { Some(Layer::read(&book,&linked(0x48))?) };
            let mut page = Layer::read(&book,screen.page())?;
            page.stage.hide_all("new_star_pos");
            if let Some(&i) = page.stage.page.names.get("minimap_Garage") {
                if let What::Picture { uid, .. } = &mut page.stage.page.objects[i].what { *uid = Some(STREET_MAP); }
            }
            let cards = if screen == Screen::Cars {
                let c = cards::Cards::open(game,&book)?;
                for n in ["vehicleSelect","vehicleStats_1","transIn"] {
                    if !page.stage.has(n) { return Err(format!("no garage scene {n}")); }
                    page.stage.play(n);
                }
                Some(c)
            } else if screen == Screen::Bought { Some(cards::Cards::open(game,&book)?) } else { None };
            Ok(Self { screen, back, page, front, cards, previous: None, targets: vec![], deck: Sheet::default(), words: book.said })
        })
    }

    fn update(&mut self, d: &Display, dt: f64) -> Res<()> {
        let at = d.at;
        let s = &mut self.page.stage;
        let word = |id| self.words.get(&id).map_or("",String::as_str);
        let got = d.got;
        let item = |n| format!("item{n}Field_Garage");
        let mut targets = vec![];
        if let Some(front) = &mut self.front {
            front.stage.say("Text.credits_bank",&money(got.money));
            front.prepare(dt);
        }
        let count = if self.screen == Screen::Challenges { d.media.events.iter().filter(|e|e.kind==media::Kind::Challenge).count() }
            else { UPGRADES.iter().map(|p|p.len()).sum::<usize>() };
        for (name,total) in [("Text.itemsUnlockedTotalString",count),
            ("Text.vehiclesUnlockedTotalString",d.media.offers.len()), ("vehiclesUnlockedTotalString",d.media.offers.len())] {
            if let Some(&i) = s.page.names.get(name) {
                if let What::Words {text,..} = &s.page.objects[i].what { s.say(name,&text.replace("%d",&total.to_string())); }
            }
        }
        match self.screen {
            Screen::Challenges => {
                s.say("Text.itemsUnlockedNumber","0");
                for j in 1..=4 { s.dim(&item(j),0.45); }
            }
            Screen::Bought => {
                let order = d.order.as_ref().ok_or("no vehicle selected")?;
                s.say("Text.afterBuyPopup_Title",word(243929));
                s.say("Text.afterBuyPopup_Copy",&word(243930).replace("%ls",&order.name));
                s.say("Text.afterBuyPopUp_goNow",word(243822));
                s.say("afterBuyPopup_back",word(243928));
                if let (Some(cards),Some(name)) = (&self.cards,d.cars.first().and_then(|id|d.media.labels.get(id)?.card.as_deref())) {
                    if self.previous.is_none() {
                        if let (Some(&i),Some((uid,image))) = (s.page.names.get("Spr.afterBuyPopup_Image"),cards.image(name)?) {
                            Arc::make_mut(&mut s.page.pictures).insert(uid,image);
                            if let What::Picture { uid: id, .. } = &mut s.page.objects[i].what { *id = Some(uid); }
                        }
                    }
                } else { s.hide("Spr.afterBuyPopup_Image",true); }
                targets.extend([(0,"Text.afterBuyPopUp_goNow".into()),(1,"afterBuyPopup_back".into())]);
            }
            Screen::Buy => {
                let (price,name,base,refusal) = match &d.order {
                    Some(Order { upgrade: Some(k), price,.. }) => (*price,word(ABILITIES[*k]),243947,243954),
                    Some(o) => (o.price,o.name.as_str(),243925,243932),
                    None => (d.depot.price,d.depot.name.as_str(),243852,243862),
                };
                let enough = got.money >= price;
                let title = if enough { base } else { refusal };
                let (a,b) = if enough { (got.money,price) } else { (price,got.money) };
                let copy = word(title+1).replacen("%d",&money(a),1).replacen("%ls",name,1)
                    .replacen("%s",name,1).replacen("%d",&money(b),1);
                s.say("Text.Garage_Message_Title",word(title));
                s.say("Text.Garage_Message_Copy", &copy);
                s.say("Text.Garage_Message_Option1", if !enough { word(235459) } else if d.order.is_none() { word(243856) } else { word(base+2) });
                s.say("Text.Garage_Message_Option2", if enough { word(216901) } else { "" });
                let (mut cars,mut tasks) = (String::new(),"");
                if let (None,Some(&(star,others,challenges))) = (&d.order,d.media.departures.brings.get(&d.depot.id)) {
                    if let Some(l) = d.media.labels.get(&star) {
                        cars = word(248767).replacen("%s",&l.make,1).replacen("%s",&l.model,1).replacen("%d",&others.to_string(),1);
                    }
                    tasks = match challenges { 0 => "", 1 => word(248768), _ => word(248769) };
                }
                s.say("Text.Garage_Message_Info1",&cars);
                s.say("Text.Garage_Message_Info2",tasks);
                s.hide("Msh.InformationSpot1",cars.is_empty());
                s.hide("Msh.InformationSpot2",tasks.is_empty());
                targets.push((if enough { 2 } else { 3 }, "Text.Garage_Message_Option1".into()));
                if enough { targets.push((3,"Text.Garage_Message_Option2".into())); }
                // Main leaves the highlight on the lower line. Move it by the
                // actual separation between the two button areas.
                if let (Some(&bar),Some(&a),Some(&b)) = (s.page.names.get("selected"),s.page.names.get("button1_area"),s.page.names.get("button2_area")) {
                    for k in 0..2 {
                        let shift = if enough && at == 3 { 0. } else { s.page.objects[a].place[k] - s.page.objects[b].place[k] };
                        s.channels.insert((bar,k as u32),s.page.objects[bar].place[k]+shift);
                    }
                }
            }
            Screen::Inside => {
                s.say("Text.title_Garage",&d.depot.name);
                let label = d.car.and_then(|id| d.media.labels.get(&id));
                s.hide("Text.GarageShop_current_ride_label",label.is_some());
                for (i,n) in ["GarageShop_VehicleName","GarageShop_ModelName"].iter().enumerate() {
                    s.say(n,label.map_or("",|l| &l.signs[i]));
                }
                // Main omits item 2. JumpToGarage is a separate page.
                targets.extend([1,3,4,5].into_iter().map(item).enumerate());
            }
            Screen::Jump => {
                // the game puts this arrow beside the garage the player is in; where exactly has not been read
                s.hide("Spr.playerInGarageIcon",true);
                for (i,g) in d.media.depots.iter().enumerate() {
                    let name = format!("GarageField{}",i+1);
                    s.say(&name,&g.name);
                    if got.garages.contains(&g.id) { targets.push((i,name)); } else { s.dim(&name,0.4); }
                }
            }
            Screen::Upgrades => {
                s.say("Text.title_Garage",word(243796));
                s.say("Text.itemsUnlockedNumber",&(0..5).map(|k|got.tier(k)).sum::<usize>().to_string());
                for (k,(n,id)) in [(1,243999),(2,244004),(4,244001),(5,244002),(6,244003)].into_iter().enumerate() {
                    let name = item(n);
                    let price = UPGRADES[k].get(got.tier(k));
                    let value = price.map_or_else(|| format!("{}/{}",got.tier(k),UPGRADES[k].len()), |&p| money(p));
                    s.say(&name, &format!("{}   {value}",word(id)));
                    if price.is_some() && k != 4 { targets.push((k,name)); } else { s.dim(&name,0.45); }
                }
            }
            Screen::Makes => {
                let first = at.saturating_sub(2).min(d.cars.len().saturating_sub(5));
                s.say("Text.vehiclesUnlockedNumber",&got.cars.len().to_string());
                for k in 0..5 {
                    let label = d.cars.get(first+k).and_then(|id|d.media.labels.get(id));
                    let name = item(k+1);
                    s.say(&name, &label.map_or(String::new(), |l| l.make.to_uppercase()));
                    s.say(&format!("Text.logo_item{}",k+1), label.map_or("", |l| &l.signs[0]));
                    if label.is_some() { targets.push((first+k,name)); }
                }
                s.hide("scrollArrowTop_Garage",first==0);
                s.hide("scrollArrowBottom_Garage",first+5>=d.cars.len());
            }
            Screen::Cars => {
                let Some(&id) = d.cars.get(at) else { return Err("no vehicle in this category".into()) };
                let l = d.media.labels.get(&id).ok_or("car without a label")?;
                let offer = d.media.offers.iter().find(|o| o.car == id).ok_or("missing car price")?;
                s.say("Text.Manufacturer_Label_Garage",&l.make.to_uppercase());
                s.say("vehiclesUnlockedNumber",&got.cars.len().to_string());
                s.say("vehicle_brand_zap",&l.signs[0]);
                s.say("vehicle_model_zap",&l.signs[1]);
                for (k,rate) in l.rates.iter().enumerate() {
                    for j in 1..=15 { s.dim(&format!("2d_stats_bar{:02}_block{j}",k+1), if j as f64 <= (rate*15.).round() { 1. } else { 0.37 }); }
                }
                let owned = got.cars.contains(&id);
                let action = word(if owned { 243822 } else { 243823 });
                s.say("Text.ButtonPrompt_Items_Middle",action);
                let price = if owned { String::new() } else { format!("    {} ",money(offer.price)) };
                s.say("garage_browser_description",&format!("{}  {}{}",l.model,l.year,price));
                if !s.plays("description") { s.play("description"); }
                targets.push((at,"Text.ButtonPrompt_Items_Middle".into()));
                if let Some(cards) = &mut self.cards {
                    if self.previous.is_none() { cards.position = at as f64; }
                    self.deck = cards.layout(s,&d.cars,d.media,at,dt)?;
                }
            }
        }
        if self.screen != Screen::Cars && self.previous != Some(at) {
            if let Some((_,name)) = targets.iter().find(|t|t.0==at) {
                if let Some(&i) = s.page.names.get(name) {
                    let pos = s.page.objects[i].place;
                    s.lay("Null_selected",pos);
                    let animation = match self.screen {
                        Screen::Jump => "select_animation",
                        Screen::Inside if at == 3 => "item5Field_Garage_select",
                        Screen::Buy => "buttonHighlight",
                        _ => "Select_animation",
                    };
                    for n in ["Select_animation","item5Field_Garage_select"] { s.stop(n); }
                    s.repeat(animation);
                }
            }
        }
        self.previous = Some(at);
        for (index,name) in &targets {
            if let Some(&i) = s.page.names.get(name) {
                let selected = if matches!(self.screen,Screen::Buy|Screen::Bought|Screen::Cars) { [1.,0.78,0.07] } else { [0.;3] };
                for (j,value) in selected.into_iter().enumerate() { s.channels.insert((i,59+j as u32),if *index == at { value } else { 1. }); }
            }
        }
        self.targets = targets;
        self.back.prepare(dt);
        self.page.prepare(dt);
        Ok(())
    }

    pub fn ready(&mut self, d: &Display, dt: f64) -> Res<()> {
        self.update(d,dt)?;
        self.back.stage.ready(&self.back.sheet)?;
        self.page.stage.ready(&self.page.sheet)?;
        if self.cards.is_some() { self.page.stage.ready(&self.deck)?; }
        if let Some(front) = &mut self.front { front.stage.ready(&front.sheet)?; }
        Ok(())
    }
    pub fn draw(&self,w:i32,h:i32, streets:Option<u32>) {
        self.back.stage.draw_as(&self.back.sheet,w,h,unit(w,h,true));
        self.page.stage.draw(&self.deck,w,h);
        self.page.stage.draw_bound(&self.page.sheet,w,h,unit(w,h,false),streets.map(|tex|(STREET_MAP,tex)));
        if let Some(front) = &self.front { front.stage.draw(&front.sheet,w,h); }
    }
    pub fn hit(&self,x:f64,y:f64) -> Option<usize> {
        let s = &self.page.stage;
        let mut spots = vec![None; s.page.objects.len()];
        self.targets.iter().find_map(|(index,name)| {
            let i = *s.page.names.get(name)?;
            let p = s.spot(i,&|o,c,v| s.channels.get(&(o,c)).copied().or_else(||
                s.on.iter().rev().find_map(|active|s.page.scenes[&active.name].tracks.iter()
                    .find(|t|t.0==o && t.1==c).map(|t|t.2.at(active.frame)))).unwrap_or(v),&mut spots,0);
            let xy = by([x-p.corner[0],y-p.corner[1]],[p.dturn[0],p.dturn[2],p.dturn[1],p.dturn[3]]);
            (0..2).all(|k| xy[k] >= 0. && xy[k] < p.size[k]*p.scale[k]).then_some(*index)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_pages_are_bound_to_real_scenes() {
        let Ok(game) = crate::data::need_game() else { assert!(std::env::var_os("DSF_GAME_DIR").is_none()); return };
        println!("Testing menusmaster.sp in {}",game.display());
        let media = media::Media::load(&game).unwrap();
        let got = Progress::read("money 100000\ngarages 1");
        for page in [Screen::Inside, Screen::Buy, Screen::Bought, Screen::Challenges, Screen::Makes, Screen::Jump, Screen::Upgrades, Screen::Cars] {
            let mut store = Store::read(&game,page).unwrap();
            let mut display = Display { screen:page, depot:&media.depots[0], got:&got, car:Some(62),
                media:&media, cars:media.offers.iter().take(7).map(|o|o.car).collect(), at:if page==Screen::Buy {2} else {0},
                order:(page==Screen::Bought).then(||Order { name:"Test".into(),price:2000,upgrade:None }) };
            store.update(&display,2.).unwrap();
            assert!(store.page.stage.said.values().all(|v|!v.contains("%d") && !v.contains("%ls")));
            if page==Screen::Cars {
                assert!(!store.deck.draws.is_empty());
                display.at=1;
                store.update(&display,1./60.).unwrap();
                let motion = store.cards.as_ref().unwrap().position;
                assert!(motion>0. && motion<1.);
            }
            if page==Screen::Buy {
                // the best car of the garage by name, and how many more
                let (star,others,_) = media.departures.brings[&media.depots[0].id];
                let info = store.page.stage.page.names["Text.Garage_Message_Info1"];
                let said = &store.page.stage.said[&info];
                assert!(said.contains(&media.labels[&star].model) && said.contains(&others.to_string()),"{said}");
                assert_eq!(store.targets.len(),2);
                display.order=Some(Order{name:"Test".into(),price:200000,upgrade:None});
                display.at=3;
                store.update(&display,0.).unwrap();
                assert_eq!(store.targets.iter().map(|t|t.0).collect::<Vec<_>>(),[3]);
            }
            assert!(!store.page.sheet.draws.is_empty(),"{page:?}");
        }
    }
}
