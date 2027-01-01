//! The two named CUTR sequences per depot and the local largeVehicleList.
//! A stock player car without a new selection passes no model ID to the script.
use super::*;

#[derive(Default)]
pub struct Departures {
    names: HashMap<u32,[String;2]>,
    large: std::collections::BTreeSet<u32>,
    /// What a garage brings to the shop: its best car, how many others, how many challenges
    pub brings: HashMap<u32,(u32,u32,usize)>,
}
impl Departures {
    pub(super) fn read(locations: &[u8], system: &[u8], challenges: &[u8]) -> Res<Self> {
        let shop = made(challenges,true)?;
        let inner = |t, key: &str| match shop.get(t,key) { Some(Value::Table(t)) => Some(*t), _ => None };
        let shop_at = inner(*shop.names.get("challengeLookupTable").ok_or("no challenges")?,"shop").ok_or("no challenges of the garages")?;
        let m = made(locations,true)?;
        let (mut names, mut brings) = (HashMap::new(), HashMap::new());
        for (_,v) in &m.tables[*m.names.get("locations").ok_or("no garages")?] {
            let Value::Table(t) = v else { continue };
            let field = |key| match m.get(*t,key) { Some(Value::Text(s)) => Ok(s.clone()), _ => Err(format!("garage without {key}")) };
            let id = field("ID")?.parse().map_err(|_| "invalid depot ID")?;
            let number = |key| field(key)?.parse::<u32>().map_err(|e| format!("{key}: {e}"));
            brings.insert(id,(number("starBuy")?,number("otherBuys")?,inner(shop_at,&format!("{id}")).map_or(0,|t| shop.tables[t].len())));
            names.insert(id,[field("smallCutscene")?,field("largeCutscene")?]);
        }
        // A local, not a Lua global. Require the unique table of numeric IDs to true.
        // garagesystem also writes into imported globals. Do not interpret that code.
        // Look only at NEWTABLE + SETTABLE R K(number) K(true) constructors.
        let (_,code,k) = constants(system)?;
        let mut sets = code.iter().enumerate().filter(|(_,w)| **w & 63 == 10).filter_map(|(i,w)| {
            let entries = code[i+1..].iter().take_while(|a| **a & 0x3fff == (w & 0x3fc0) | 9);
            let set = entries.map(|a| {
                let key = (a >> 23).checked_sub(256)? as usize;
                let value = (a >> 14 & 511).checked_sub(256)? as usize;
                if !matches!(k.get(value),Some(Value::Text(s)) if s == "true") { return None; }
                match k.get(key)? { Value::Text(n) => n.parse::<u32>().ok(), _ => None }
            }).collect::<Option<std::collections::BTreeSet<_>>>()?;
            (!set.is_empty()).then_some(set)
        });
        let large = sets.next().ok_or("no large vehicle list")?;
        if names.is_empty() || sets.next().is_some() { return Err("ambiguous garage scene data".into()); }
        Ok(Self { names, large, brings })
    }
    pub fn scene(&self, depot:u32, choice:Option<u32>) -> Option<&str> {
        Some(&self.names.get(&depot)?[choice.is_some_and(|id|self.large.contains(&id)) as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garage_exit_tracks_match_all_ten_depots() {
        let Ok(game) = crate::data::need_game() else { assert!(std::env::var_os("DSF_GAME_DIR").is_none()); return };
        let media = Media::load(&game).unwrap();
        let d = &media.departures;
        assert_eq!((media.depots.len(), d.names.len(),d.large.len()),(10,10,20));
        // the first garage has no challenge, the second one, the third several
        assert_eq!([1,2].map(|id| d.brings[&id].2),[0,1]);
        assert!(d.brings[&3].2 > 1);
        assert!(media.depots.iter().all(|g| { let (car,others,_) = d.brings[&g.id]; others > 0 && media.labels.contains_key(&car) }));
        let directory = crate::cutscene::names(&game).unwrap();
        let mut ids = std::collections::BTreeSet::new();
        for depot in &media.depots {
            for choice in [None,d.large.first().copied()] {
                let name = d.scene(depot.id, choice).unwrap();
                let id = directory.iter().find(|e| e.0.eq_ignore_ascii_case(name)).unwrap().1;
                assert!(ids.insert(id));
                let scene = crate::cutscene::Scene::open(&game,&id.to_string()).unwrap();
                assert!((5.99..8.01).contains(&scene.long));
                let hero = scene.cars().find(|t|t.hero()).unwrap();
                for t in [0.,scene.long*0.5,scene.long-0.01] {
                    let ride = hero.ride(t).unwrap();
                    let view = scene.view(t,16./9.,&|i|scene.stands(i,t)).unwrap();
                    assert!(view.fov.is_finite() && view.fov>0. && view.eye.iter().chain(&ride.at).all(|x|x.is_finite()));
                }
            }
        }
        assert_eq!(ids,(39..59).collect());
    }
}
