//! Where the data is and how it is read. For now these are the files saved by the Python exporters for the web viewer (m1/viewer).
use crate::{json::Json, math::V3, png};
use std::{env, fs, path::PathBuf};

pub struct Data { pub viewer: PathBuf }

/// What the physics needs to know about a car
#[derive(Clone)]
pub struct Drive { pub params: Vec<f64>, pub wheels: Vec<(V3, f64)>, pub hub_y: f64, pub min: V3, pub max: V3 } // wheels: hub, radius

impl Data {
    /// DSF_DATA, or m1/viewer in one of the folders above the program or the current one
    pub fn find() -> Result<Data, String> {
        if let Some(d) = env::var_os("DSF_DATA") { return Ok(Data { viewer: d.into() }); }
        for s in [env::current_exe().ok(), env::current_dir().ok()].iter().flatten() {
            for d in s.ancestors() {
                for v in ["m1/viewer", "rebase/m1/viewer"] { let v = d.join(v); if v.join("cars/index.js").exists() { return Ok(Data { viewer: v }); } }
            }
        }
        Err("No data: m1/viewer/cars/index.js not found. Run the exporters first (m1/README.md).".into())
    }
    pub fn bytes(&self, name: &str) -> Result<Vec<u8>, String> { let p = self.viewer.join(name); fs::read(&p).map_err(|e| format!("{}: {e}", p.display())) }
    pub fn text(&self, name: &str) -> Result<String, String> { String::from_utf8(self.bytes(name)?).map_err(|_| format!("{name}: not UTF-8")) }
    pub fn json(&self, name: &str) -> Result<Json, String> { Json::parse(&self.text(name)?).map_err(|e| format!("{name}: {e}")) }
    pub fn png(&self, name: &str) -> Result<png::Image, String> { png::read(&self.bytes(name)?).map_err(|e| format!("{name}: {e}")) }
    /// The value of `window.NAME=` in one of the .js data files
    pub fn var(&self, file: &str, name: &str) -> Result<Json, String> { find_var(&self.text(file)?, name).map_err(|e| format!("{file}: {e}")) }
    pub fn car(&self, id: u32) -> Result<Json, String> { self.var(&format!("cars/{id}.js"), "CAR") }
    pub fn logs(&self) -> PathBuf { self.viewer.join("../../m5/logs") }
}

fn find_var(text: &str, name: &str) -> Result<Json, String> {
    let key = format!("window.{name}="); let from = text.find(&key).ok_or(format!("no {key}"))? + key.len();
    let rest = &text[from..]; let body = &rest[..rest.find(";window.").unwrap_or_else(|| rest.trim_end().trim_end_matches(';').len())];
    if let Some(s) = body.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) { return Ok(Json::Str(s.into())); }
    Json::parse(body)
}

pub fn drive(car: &Json) -> Drive {
    let d = &car["drive"]; let mut params = vec![0.; 700];
    for (k, v) in d["params"].obj() { if let Some(p) = k.parse::<usize>().ok().and_then(|i| params.get_mut(i)) { *p = v.f(); } }
    Drive { params, wheels: d["wheels"].arr().iter().map(|w| (w["hub"].v3(), w["radius"].f())).collect(), hub_y: d["hubY"].f(), min: car["min"].v3(), max: car["max"].v3() }
}
