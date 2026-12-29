//! How a drive for a film was made, in one line. A film (film.rs) that carries these lines needs no takes beside it: whoever opens it lets the program make them, so a scene is one small text file that can be passed on.
//!   drive NAME [place=1 | at=x,z,heading] [car=62] [body=0] [paint=0] [seconds=40] [wild=0.5] [traffic=36] [people=36]     the program drives by itself (`--drive`)
//!   drive NAME after=LEAD[,OTHER] [gap=12] ...                      behind the car of the drive LEAD, in its traffic, avoiding all that are named
//! The name counts too: it decides which way the driver turns. Beside every take made so lies NAME.recipe with its line.
use crate::pack::Res; use std::path::Path;

#[derive(Clone, PartialEq, Debug)] pub struct Recipe { pub name: String, pub place: usize, pub at: Option<[f64; 3]>, pub after: Vec<String>, pub gap: f64, pub car: u32, pub body: usize, pub paint: usize, pub seconds: f64, pub wild: f64, pub traffic: f64, pub people: f64 }
/// What can be said about a drive; on the command line with -- in front
pub const WORDS: [&str; 11] = ["place", "at", "after", "gap", "car", "body", "paint", "seconds", "wild", "traffic", "people"];
/// Names of takes and films become names of files
pub fn plain(n: &str) -> Res<()> { if n.is_empty() || n.len() > 60 || n.starts_with('-') || !n.chars().all(|c| c.is_alphanumeric() || "-_.".contains(c)) || n.contains("..") { Err(format!("\"{n}\" cannot be a name: letters, digits, - and _ only")) } else { Ok(()) } }
impl Recipe {
    pub fn read(rest: &str) -> Res<Recipe> {
        let mut w = rest.split_whitespace(); let name = w.next().ok_or("drive: a name first")?.to_string(); plain(&name)?; let mut r = Recipe { name, place: 1, at: None, after: vec![], gap: 12., car: 62, body: 0, paint: 0, seconds: 40., wild: 0.5, traffic: 36., people: 36. };
        for p in w {
            let (k, v) = p.split_once('=').ok_or_else(|| format!("{p}: name=value"))?; let whole = || v.parse::<u32>().map_err(|_| format!("{k}: {v} is not a whole number")); let num = |v: &str, lo: f64, hi: f64| v.parse::<f64>().ok().filter(|x| (lo..=hi).contains(x)).ok_or_else(|| format!("{k}: {v} is not a number from {lo} to {hi}"));
            match k {
                "place" => r.place = whole()? as usize, "car" => r.car = whole()?, "body" => r.body = whole()? as usize, "paint" => r.paint = whole()? as usize, "gap" => r.gap = num(v, 5., 80.)?, "seconds" => r.seconds = num(v, 2., 600.)?, "wild" => r.wild = num(v, 0., 1.)?, "traffic" => r.traffic = num(v, 0., 60.)?, "people" => r.people = num(v, 0., 60.)?,
                "at" => r.at = Some(<[f64; 3]>::try_from(v.split(',').map(|x| num(x, -1e5, 1e5)).collect::<Res<Vec<_>>>()?).map_err(|_| "at: x,z,heading")?), "after" => { r.after = v.split(',').map(String::from).collect(); for n in &r.after { plain(n)?; } }
                _ => return Err(format!("a drive has no {k}")) }
        } if r.after.contains(&r.name) { return Err(format!("drive {}: it cannot follow itself", r.name)); } Ok(r)
    }
    /// Everything is said, also what is as usual: the usual may change one day. A car that follows another has the place and the traffic of that one
    pub fn text(&self) -> String { let from = if !self.after.is_empty() { format!("after={} gap={}", self.after.join(","), self.gap) } else { format!("{} traffic={} people={}", self.at.map_or(format!("place={}", self.place), |a| format!("at={},{},{}", a[0], a[1], a[2])), self.traffic, self.people) }; format!("drive {} {from} car={} body={} paint={} seconds={} wild={}\n", self.name, self.car, self.body, self.paint, self.seconds, self.wild) }
    /// The same for the command line
    pub fn args(&self) -> Vec<String> { let t = self.text(); let mut w = t.split_whitespace().skip(1); let mut o = vec!["--drive".to_string(), w.next().unwrap_or("").into()]; for (k, v) in w.filter_map(|p| p.split_once('=')) { o.extend([format!("--{k}"), v.to_string()]); } o }
}
/// Are the drives of a film in the right order, each once
pub fn check(all: &[Recipe]) -> Res<()> { for (i, r) in all.iter().enumerate() { if all[..i].iter().any(|q| q.name == r.name) { return Err(format!("two drives are called {}", r.name)); } if let Some(n) = r.after.iter().find(|n| all[i..].iter().any(|q| q.name == **n)) { return Err(format!("drive {}: {n} has to stand above it", r.name)); } } Ok(()) }
/// Those that have to be made, in this order. dir: where the takes lie. A drive that is there but was made in another way is left alone: it may be somebody's own
pub fn missing<'a>(dir: &Path, all: &'a [Recipe]) -> Res<Vec<&'a Recipe>> {
    let mut l: Vec<&Recipe> = vec![]; for r in all {
        if !dir.join(format!("{}.take", r.name)).exists() { l.push(r); continue; }
        match std::fs::read_to_string(dir.join(format!("{}.recipe", r.name))) { Ok(t) if t.trim() == r.text().trim() => if r.after.iter().any(|n| l.iter().any(|q| q.name == *n)) { l.push(r); }, _ => return Err(format!("there is a drive {} already, made in another way: give the one in the film another name", r.name)) }
    } Ok(l)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn comes_back() {
        for l in ["a", "a at=-1.5,20,90 car=171 paint=2 body=1 seconds=12.5 wild=0 traffic=0 people=10", "b after=a,c gap=26 car=271"] { let r = Recipe::read(l).unwrap(); assert_eq!(Recipe::read(r.text().strip_prefix("drive ").unwrap()).unwrap(), r); let a = r.args(); assert_eq!((a[0].as_str(), a[1].as_str(), a.len() % 2), ("--drive", r.name.as_str(), 0)); assert!(a[2..].chunks(2).all(|p| WORDS.contains(&&p[0][2..]))); }
        for bad in ["", "../a", "a b", "a car=x", "a seconds=1", "a wild=2", "a at=1,2", "a after=a", "a fast=1", "a at=nan,0,0", "a after=../x"] { assert!(Recipe::read(bad).is_err(), "{bad}"); }
    }
    #[test] fn only_what_is_missing() {
        let d = std::env::temp_dir().join(format!("redsf-recipe-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let all = [Recipe::read("a seconds=5").unwrap(), Recipe::read("b after=a").unwrap(), Recipe::read("c").unwrap()]; let names = || missing(&d, &all).map(|l| l.iter().map(|r| r.name.clone()).collect::<String>());
        let there = |r: &Recipe| { std::fs::write(d.join(format!("{}.take", r.name)), "").unwrap(); std::fs::write(d.join(format!("{}.recipe", r.name)), r.text()).unwrap(); }; assert_eq!(names().unwrap(), "abc"); there(&all[1]); assert_eq!(names().unwrap(), "abc", "the one that follows is made anew with its lead"); there(&all[0]); assert_eq!(names().unwrap(), "c");
        std::fs::write(d.join("c.take"), "").unwrap(); assert!(names().is_err(), "somebody's own drive"); std::fs::remove_dir_all(d).unwrap(); assert!(check(&all).is_ok()); assert!(check(&[all[1].clone(), all[0].clone()]).is_err()); assert!(check(&[all[0].clone(), all[0].clone()]).is_err());
    }
}
