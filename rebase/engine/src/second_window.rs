//! Both windows are owned by the one winit event loop. The other window
//! has its own surface. Destroy the surface before dropping its native handle.
use super::*;
use std::time::Instant;

struct View {
    window: Own,
    surface: Option<gpu::Surface>,
}

impl Drop for View {
    fn drop(&mut self) {
        if let Some(s) = self.surface.take() { s.retire(); }
    }
}

#[derive(Default)]
pub(super) struct Extra {
    want: bool,
    view: Option<View>,
    checked: Option<Instant>,
}

fn another(first: &Own) -> Option<winit::monitor::MonitorHandle> {
    let here = first.current_monitor().or_else(|| first.primary_monitor())?;
    first.available_monitors().find(|m| *m != here)
}

fn create(active: &ActiveEventLoop, first: &Own) -> Result<View, String> {
    let monitor = another(first).ok_or("no second monitor")?;
    let size = monitor.size();
    let at = monitor.position();
    let attrs = looks(true).with_title("ReDSF  |  P2").with_active(false)
        .with_position(PhysicalPosition::new(at.x + (size.width / 20) as i32, at.y + (size.height / 20) as i32))
        .with_inner_size(PhysicalSize::new(size.width * 9 / 10, size.height * 9 / 10));
    let w = active.create_window(attrs).map_err(|e| e.to_string())?;
    let surface = gpu::Surface::new(w.display_handle().map_err(|e| e.to_string())?.as_raw(),
        w.window_handle().map_err(|e| e.to_string())?.as_raw(), w.scale_factor())?.sized(w.inner_size().into());
    w.set_visible(true);
    Ok(View { window: w, surface: Some(surface) })
}

impl Extra {
    pub(super) fn update(&mut self, active: &ActiveEventLoop, first: &Own) {
        if self.want && self.view.is_none() {
            match create(active, first) {
                Ok(view) => { self.view = Some(view); self.checked = Some(Instant::now()); }
                Err(e) => { self.want = false; crate::log::note(&format!("second window: {e}")); }
            }
        }
        if self.want && self.checked.is_none_or(|t| t.elapsed() >= Duration::from_millis(500)) {
            self.checked = Some(Instant::now());
            if first.available_monitors().take(2).count() < 2 { self.want = false; }
        }
        if !self.want { self.view = None; }
    }

    pub(super) fn forward(&mut self, id: WindowId, event: &WindowEvent) -> bool {
        if self.view.as_ref().is_none_or(|v| v.window.id() != id) { return false; }
        match event {
            WindowEvent::CloseRequested => { self.want = false; false }
            WindowEvent::KeyboardInput { .. } | WindowEvent::Focused(false) => true,
            _ => false,
        }
    }
}

pub type Metrics = ((i32, i32), f64, f64);

fn metrics(w: &Own) -> Metrics {
    // winit handles WM_DPICHANGED and proposes the old logical size at the
    // new scale. Query physical size, DPI and rate again after pumping events.
    let s = w.inner_size();
    let size = if w.is_minimized() == Some(true) { (0, 0) } else { (s.width as i32, s.height as i32) };
    let rate = w.current_monitor().and_then(|m| m.refresh_rate_millihertz()).unwrap_or(60000);
    (size, w.scale_factor(), rate as f64 * 0.001)
}

impl Window {
    pub fn has_another(&self) -> bool { self.own(|w| another(w).is_some()) }
    pub fn request_extra(&self, on: bool) { self.ears.borrow_mut().extra.want = on; }
    pub fn extra_requested(&self) -> bool { self.ears.borrow().extra.want }
    pub fn extra_front(&self) -> bool { self.ears.borrow().extra.view.as_ref().is_some_and(|v| v.window.has_focus()) }
    pub fn displays(&self) -> Option<[Metrics; 2]> {
        let e = self.ears.borrow();
        Some([metrics(e.own.as_ref()?), metrics(&e.extra.view.as_ref()?.window)])
    }
    pub fn offer_extra(&self, image: &gpu::Image) -> Result<bool, String> {
        let mut e = self.ears.borrow_mut();
        let Some(v) = &mut e.extra.view else { return Ok(false) };
        let Some(s) = v.surface.as_mut() else { return Ok(false) };
        s.offer(image, 1)
    }
}
