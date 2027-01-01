//! "New game" and "New Game+" of the page "Play": what was earned begins anew. The story is not built, so neither is a campaign yet; New Game+ is ours, the original has none.
use super::*;
impl Game {
    /// What was earned until now stays in progress-1.txt, progress-2.txt ... beside the new one; without that copy nothing begins anew
    pub fn begin_anew(&mut self, plus: bool) -> Result<(), String> {
        if let Some(p) = dsf::data::progress().filter(|p| self.goals.kept && p.exists()) {
            let to = (1..).map(|n| p.with_file_name(format!("progress-{n}.txt"))).find(|q| !q.exists()).unwrap();
            std::fs::copy(&p, &to).map_err(|e| format!("The old progress could not be kept, nothing was changed: {e}"))?; dsf::log!("a new game; the progress before it: {}", to.display());
        }
        self.stop_mission(); self.police.end(); self.goals.got = self.goals.got.again(plus); self.goals.purse = (self.goals.got.money, 0.); self.write_goals();
        if self.camera == 4 && self.goals.got.extras[2] == 0 { self.camera = 0; } if !plus { self.choose(62, 0)?; } // the car ReDSF starts with
        self.place = 0; self.menu.open = false; self.respawn()
    }
}
