//! A deadline per output. Missing one refresh does not create a backlog.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Display {
    pub size: (i32, i32),
    pub scale: f64,
    pub hz: f64,
}

#[cfg(any(windows, test))]
#[derive(Default)]
pub struct Clock {
    due: f64,
    last: Option<f64>,
    rate: f64,
}
#[cfg(any(windows, test))]
impl Clock {
    pub fn frame(&mut self, now: f64, display: Display) -> Option<f64> {
        let (w, h) = display.size;
        if w < 32 || h < 32 { self.last = None; return None; }
        let rate = if display.hz.is_finite() && display.hz > 0. { display.hz.clamp(1., 1000.) } else { 60. };
        if self.rate != rate || self.last.is_none() {
            self.rate = rate;
            self.due = now;
        }
        if now + 1e-8 < self.due { return None; }
        let elapsed = self.last.replace(now).map_or(0., |prev| (now - prev).clamp(0., 0.1));
        self.due += (1. + ((now - self.due).max(0.) * rate).floor()) / rate;
        Some(elapsed)
    }
}

impl Game {
    // Restore the primary view even when recording the secondary one fails.
    pub fn draw_display(&mut self, second: bool, display: Display, dt: f64, shift: [f64; 2]) -> Res<()> {
        let style = self.screen.look;
        let (sun, ease) = (self.screen.sun, self.screen.ease);
        if second { self.exchange_view(); }
        self.screen.sun = sun;
        self.screen.ease = ease;
        self.screen.look = render::Style { twice: false, hdr: 0, ..style };
        self.hud.display(Some(display.scale));
        let (w, h) = display.size;
        let result = self.screen.resize(w, h).and_then(|_| self.draw(dt, shift));
        self.screen.look = style;
        if second { self.exchange_view(); }
        result
    }
}

#[cfg(windows)]
pub struct Desktop {
    start: Instant,
    clocks: [Clock; 2],
}

#[cfg(windows)]
impl Game {
    pub fn one_display(&mut self) {
        if let Some(l) = &mut self.local { l.views.windows = false; }
        self.toast = (dsf::lang::say("Back on one display"), 4.);
    }
}

#[cfg(windows)]
impl Desktop {
    pub fn new() -> Self { Self { start: Instant::now(), clocks: Default::default() } }

    pub fn draw(&mut self, g: &mut Game, win: &Window, shift: [f64; 2]) -> Res<bool> {
        // The extra window is made on the next pump, after leaving the menu.
        let Some(panels) = win.displays() else { return Ok(false) };
        let now = self.start.elapsed().as_secs_f64();
        let mut drew = false;
        for (i, (size, scale, hz)) in panels.into_iter().enumerate() {
            let display = Display { size, scale, hz };
            let Some(dt) = self.clocks[i].frame(now, display) else { continue };
            drew = true;
            if i == 0 { g.panels_step(size, dt); }
            g.draw_display(i == 1, display, dt, shift)?;
            if i == 0 {
                gpu().offer_primary(g.screen.out())?;
            } else if let Some(l) = &g.local {
                if let Err(e) = win.offer_extra(l.views.screen.out()) {
                    if gpu::gone() { return Err(e); }
                    dsf::log::note(&format!("second display: {e}"));
                    win.request_extra(false);
                    g.one_display();
                }
            }
        }
        if !drew { std::thread::sleep(std::time::Duration::from_millis(1)); }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn panel(hz: f64) -> Display { Display { size: (1920, 1080), scale: 1., hz } }
    #[test]
    fn independent_refresh_and_recovery() {
        let mut clocks = [Clock::default(), Clock::default()];
        let mut frames = [0; 2];
        for i in 0..1000 {
            for (j, hz) in [144., 60.].into_iter().enumerate() {
                if clocks[j].frame(i as f64 / 1000., panel(hz)).is_some() { frames[j] += 1; }
            }
        }
        assert_eq!(frames, [144, 60]);
        assert!(clocks[1].frame(1., Display { size: (0, 0), ..panel(60.) }).is_none());
        assert_eq!(clocks[1].frame(3., panel(120.)), Some(0.));
        assert!(clocks[1].frame(3.005, panel(120.)).is_none());
        assert!(clocks[1].frame(3.009, panel(120.)).is_some());
        assert_eq!(clocks[0].frame(20., panel(144.)), Some(0.1));
        assert!(clocks[0].frame(20., panel(144.)).is_none());
    }
    #[test]
    fn moving_between_scales_and_fitting() {
        let at = |scale| dsf::hud::unit(1920, 1080, scale);
        assert_eq!([at(None), at(Some(1.)), at(Some(1.5))], [1.5, 1., 1.5]);
        assert_eq!(dsf::hud::unit(640, 360, Some(1.5)), 0.5);
        assert_eq!(at(Some(f64::NAN)), 1.5);
    }
}
