//! The menu the makers of the game left in it, as the player's own copy has it: its pages, entries and explanations come out of the game's script (configuration/gamepausemenu.lua), none of them stands in our files.
//! The pages of missions, activities and challenges are made by another script (progressionsystem.lua) and are not read yet: entries lead to them, but there is no page.
use super::*;
/// to: the page it opens, which need not exist; the game has such entries too
#[derive(Clone, Debug, PartialEq)] pub struct Entry { pub name: String, pub to: String, pub info: String }
#[derive(Debug)] pub struct Pages(pub Vec<(String, Vec<Entry>)>);
const MENU: &str = "configuration/gamepausemenu.lua";
impl Pages {
    pub fn read(game: &Path) -> Res<Pages> {
        let files = files(game)?; let mut vm = Vm::new(world::Queries::default())?; for ((pack, path), b) in files.chunks.iter().filter(|c| c.0.0 == "scriptsluascripts") { vm.keep(&format!("{pack}:{path}"), b)?; }
        let list = |n: &str| files.chunks.keys().find(|k| k.1.ends_with(n)).map(|k| Value::from(k.1.as_str())).ok_or_else(|| format!("no script {n}")); vm.run(include_bytes!("devmenu.lua"), "devmenu.lua")?;
        let all = vm.call("dev_menu", &[list("enginecutscenedirectory.lua")?, list("preloadeddirectory.lua")?, MENU.into()])?; let text = |v: Option<&Value>| v.and_then(Value::text).unwrap_or("").to_string();
        let all: Vec<_> = all.list().iter().map(|p| { let p = p.list(); (text(p.first()), p.iter().skip(1).map(|e| { let e = e.list(); Entry { name: text(e.first()), to: text(e.get(1)), info: text(e.get(2)) } }).collect::<Vec<_>>()) }).collect();
        if all.iter().any(|p| p.0 == "Pause") { Ok(Pages(all)) } else { Err(format!("the script of the makers' menu has no first page, only {:?}", all.iter().map(|p| p.0.as_str()).collect::<Vec<_>>())) }
    }
    pub fn find(&self, name: &str) -> Option<usize> { self.0.iter().position(|p| p.0 == name) }
}
