//! Small JSON reader for the files saved by the exporters.
use crate::math::V3;
use std::ops::Index;

#[derive(Debug, Clone)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
static NULL: Json = Json::Null;

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut r = Reader { s: text.as_bytes(), at: 0 };
        let v = r.value()?;
        r.space();
        if r.at < r.s.len() { return Err(r.wrong("end")); }
        Ok(v)
    }
    pub fn num(&self) -> Option<f64> { match self { Json::Num(x) => Some(*x), Json::Bool(b) => Some(*b as i32 as f64), _ => None } }
    /// Number, 0 when missing
    pub fn f(&self) -> f64 { self.num().unwrap_or(0.) }
    pub fn b(&self) -> bool { match self { Json::Bool(b) => *b, Json::Num(x) => *x != 0., _ => false } }
    pub fn str(&self) -> &str { if let Json::Str(s) = self { s } else { "" } }
    pub fn arr(&self) -> &[Json] { if let Json::Arr(a) = self { a } else { &[] } }
    pub fn obj(&self) -> &[(String, Json)] { if let Json::Obj(o) = self { o } else { &[] } }
    pub fn is_null(&self) -> bool { matches!(self, Json::Null) }
    pub fn v3(&self) -> V3 { [self[0].f(), self[1].f(), self[2].f()] }
}
impl Index<&str> for Json {
    type Output = Json;
    fn index(&self, k: &str) -> &Json { self.obj().iter().find(|(n, _)| n == k).map_or(&NULL, |(_, v)| v) }
}
impl Index<usize> for Json {
    type Output = Json;
    fn index(&self, i: usize) -> &Json { self.arr().get(i).unwrap_or(&NULL) }
}

struct Reader<'a> { s: &'a [u8], at: usize }
impl Reader<'_> {
    fn wrong(&self, want: &str) -> String { format!("JSON: expected {want} at byte {}", self.at) }
    fn space(&mut self) { while self.s.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) { self.at += 1; } }
    fn eat(&mut self, c: u8) -> bool { self.space(); let ok = self.s.get(self.at) == Some(&c); self.at += ok as usize; ok }
    fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
        if self.s[self.at..].starts_with(w.as_bytes()) { self.at += w.len(); Ok(v) } else { Err(self.wrong(w)) }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.s.get(self.at) {
            Some(b'{') => {
                self.at += 1; let mut o = vec![];
                if self.eat(b'}') { return Ok(Json::Obj(o)); }
                loop {
                    self.space(); let k = self.string()?;
                    if !self.eat(b':') { return Err(self.wrong(":")); }
                    o.push((k, self.value()?));
                    if self.eat(b'}') { return Ok(Json::Obj(o)); }
                    if !self.eat(b',') { return Err(self.wrong(", or }")); }
                }
            }
            Some(b'[') => {
                self.at += 1; let mut a = vec![];
                if self.eat(b']') { return Ok(Json::Arr(a)); }
                loop {
                    a.push(self.value()?);
                    if self.eat(b']') { return Ok(Json::Arr(a)); }
                    if !self.eat(b',') { return Err(self.wrong(", or ]")); }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            _ => {
                let from = self.at;
                while self.s.get(self.at).is_some_and(|c| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) { self.at += 1; }
                std::str::from_utf8(&self.s[from..self.at]).ok().and_then(|t| t.parse().ok()).map(Json::Num).ok_or_else(|| self.wrong("a value"))
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if self.s.get(self.at) != Some(&b'"') { return Err(self.wrong("a string")); }
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let from = self.at;
            while self.s.get(self.at).is_some_and(|c| *c != b'"' && *c != b'\\') { self.at += 1; }
            out.extend_from_slice(&self.s[from..self.at]);
            let end = self.s.get(self.at) == Some(&b'"');
            if end { self.at += 1; return String::from_utf8(out).map_err(|_| self.wrong("UTF-8")); }
            let c = *self.s.get(self.at + 1).ok_or_else(|| self.wrong("the end of a string"))?;
            self.at += 2;
            match c {
                b'n' => out.push(b'\n'), b't' => out.push(b'\t'), b'r' => out.push(b'\r'), b'b' => out.push(8), b'f' => out.push(12),
                b'u' => {
                    let mut code = self.hex()?;
                    if (0xD800..0xDC00).contains(&code) && self.s[self.at..].starts_with(b"\\u") { self.at += 2; code = 0x10000 + ((code - 0xD800) << 10) + (self.hex()? & 0x3FF); }
                    out.extend_from_slice(char::from_u32(code).unwrap_or('\u{FFFD}').to_string().as_bytes());
                }
                c => out.push(c),
            }
        }
    }
    fn hex(&mut self) -> Result<u32, String> {
        let t = self.s.get(self.at..self.at + 4).and_then(|q| std::str::from_utf8(q).ok()).and_then(|q| u32::from_str_radix(q, 16).ok());
        self.at += 4; t.ok_or_else(|| self.wrong("4 hex digits"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads() {
        let v = Json::parse(r#" {"a":[1,-2.5e-3,true,null],"b":{"c":"x\"\u0105\n"}, "d":[] } "#).unwrap();
        assert_eq!(v["a"][1].f(), -0.0025); assert!(v["a"][2].b()); assert!(v["a"][3].is_null()); assert_eq!(v["b"]["c"].str(), "x\"ą\n");
        assert!(v["none"]["deeper"][3].is_null()); assert!(v["d"].arr().is_empty());
        for bad in ["", "{", "[1,]", "{\"a\" 1}", "[1] 2", "\"abc", "\"\\u12", "tru"] { assert!(Json::parse(bad).is_err(), "{bad}"); }
    }
}
