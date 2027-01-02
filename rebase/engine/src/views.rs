//! A pair of independently rendered views. A menu covers the whole display.
//! The city, its meshes and the simulation stay in Game.
use crate::*;

// Keep traffic beside the car visible on narrow halves. A tuning choice,
// not a measured FOV. Limit the change on portrait windows.
pub fn wider(degrees: f64, (w, h): (i32, i32)) -> f64 {
    let factor = (4. * h as f64 / (3. * w as f64)).clamp(1., 1.5);
    ((degrees * RAD * 0.5).tan() * factor).atan() * 2. / RAD
}

pub struct Pair {
    pub screen: Screen,
    painter: CarPainter,
    pub hud: Hud,
    joined: Option<Image>,
    pub windows: bool,
}

impl Pair {
    pub fn new(g: &Game) -> Res<Self> {
        let m = &g.media;
        let mut screen = Screen::new(&m.moods, &m.skies, &m.noise, &m.spots, &m.shades)?;
        screen.look = g.screen.look;
        let mut hud = Hud::new(m)?;
        let game = data::need_game()?;
        hud.chart(dsf::map::streets(&game)?)?;
        hud.play(dsf::scenes::Page::read(&game, "SinglePlayer", "Master", "Master").ok().map(dsf::scenes::Stage::new));
        hud.clear = g.hud.clear;
        Ok(Self { screen, painter: CarPainter::new(&m.blob)?, hud, joined: None, windows: false })
    }
}

impl local::Local {
    // Reserve the last slot before traffic and pedestrians can claim it. The
    // other player is a fully posed car, never a second traffic controller.
    pub fn standing(&self, city: &City, rest: f64) -> dsf::carmodel::Stands<'_> {
        let d = &self.driver;
        let s = Game::interpolate(&d.shots, rest, d.half);
        let k = dsf::city::CROWD - 1;
        city.set_other(k, &d.model.entries());
        dsf::carmodel::Stands {
            who: 1 << 38, k, model: &d.model, paint: d.model.paint,
            mid: s.pos, places: d.model.poses(&d.car, &s),
            brake: if len(d.car.vel) < 0.32 { 3. } else { d.brake * 3. },
            back: traffic::word(traffic::flash(d.blink.0, d.blink.1), d.wail) + (d.car.gear < 0) as u8 as f32,
            cell: city.light_at(s.pos),
        }
    }
}

impl Game {
    pub fn windows(&self) -> bool { self.local.as_ref().is_some_and(|l| l.views.windows) }

    pub fn split_visible(&self) -> bool { self.local.is_some() && !self.menu.open }

    pub(super) fn exchange_view(&mut self) {
        self.exchange();
        if let Some(l) = &mut self.local {
            std::mem::swap(&mut self.screen, &mut l.views.screen);
            std::mem::swap(&mut self.painter, &mut l.views.painter);
            std::mem::swap(&mut self.hud, &mut l.views.hud);
            self.city.set_car(&self.model.entries());
        }
        // each driver reads his own place and his own result
        if let Some(d) = self.contest_duty() { self.menu.duty.now = d; }
    }

    pub fn draw_pair(&mut self, (w, h): (i32, i32), dt: f64, shift: [f64; 2]) -> Res<()> {
        if w < 32 || h < 16 { return Err("Split view too small".into()); }
        self.panels_step((w, h), dt);
        self.hud.display(None);
        if let Some(l) = &mut self.local { l.views.hud.display(None); }
        let left = w / 2;
        let style = self.screen.look;
        let result = (|| {
            // Generated frames and HDR require a matching composite path.
            self.screen.look.twice = false;
            self.screen.look.hdr = 0;
            self.screen.resize(left, h)?;
            self.draw(dt, shift)?;
            let l = self.local.as_mut().ok_or("no second view")?;
            l.views.screen.look = self.screen.look;
            l.views.screen.sun = self.screen.sun;
            l.views.screen.ease = self.screen.ease;
            l.views.screen.resize(w - left, h)?;
            self.exchange_view();
            let right = self.draw(dt, shift);
            self.exchange_view();
            right?;
            let pair = &mut self.local.as_mut().unwrap().views;
            if pair.joined.as_ref().is_none_or(|i| (i.w, i.h) != (w as u32, h as u32)) {
                pair.joined = Some(Image::target(w as u32, h as u32, 1, gpu::RGBA8)?);
            }
            join(self.screen.out(), pair.screen.out(), pair.joined.as_ref().unwrap())
        })();
        self.screen.look = style;
        result
    }

    pub fn output(&self) -> &Image {
        if self.split_visible() {
            if let Some(i) = self.local.as_ref().and_then(|l| l.views.joined.as_ref()) { return i; }
        }
        self.screen.out()
    }

    pub fn output_picture(&self) -> Res<png::Image> {
        if !self.split_visible() { return self.screen.picture(false); }
        let i = self.output();
        let mut px = i.read()?;
        for p in px.chunks_exact_mut(4) { p[3] = 255; }
        Ok(png::Image { w: i.w as usize, h: i.h as usize, px })
    }
}

// One GPU copy per half, no CPU readback. The odd column belongs to P2.
#[cfg(not(metal))]
fn join(a: &Image, b: &Image, out: &Image) -> Res<()> {
    use dsf::vk::*;
    let g = gpu();
    let part = VkImageSubresourceLayers { aspectMask: VK_IMAGE_ASPECT_COLOR_BIT as u32, mipLevel: 0, baseArrayLayer: 0, layerCount: 1 };
    let at = |x: u32, y: u32, z| VkOffset3D { x: x as i32, y: y as i32, z };
    g.wait();
    for (x, i) in [(0, a), (a.w, b)] {
        let region = VkImageBlit {
            srcSubresource: part, srcOffsets: [at(0, 0, 0), at(i.w, i.h, 1)],
            dstSubresource: part, dstOffsets: [at(x, 0, 0), at(x + i.w, i.h, 1)],
        };
        g.d.vkCmdBlitImage(g.cmd(), i.image, VK_IMAGE_LAYOUT_GENERAL, out.image,
            VK_IMAGE_LAYOUT_GENERAL, 1, &region, VK_FILTER_NEAREST);
    }
    g.wait();
    Ok(())
}

#[cfg(metal)]
fn join(_: &Image, _: &Image, _: &Image) -> Res<()> { Err("Split screen requires Vulkan".into()) }
