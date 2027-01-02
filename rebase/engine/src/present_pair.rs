//! Two Windows swapchains. Poll each one without waiting for a refresh.
//! In this mode the two acquire semaphores in a frame belong to the two
//! windows, not to generated and real frames. The final submit fences both.
use super::*;

impl Gpu {
    pub fn offer_primary(&self, image: &Image) -> Result<bool, String> {
        let mut guard = self.window.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = guard.as_mut() else { return Ok(false) };
        let room = self.space.load(Relaxed);
        if room != 0 { s.room = ((room >> 32) as u32, room as u32); }
        s.offer(image, 0)
    }
}

impl Surface {
    pub(crate) fn offer(&mut self, src: &Image, slot: usize) -> Result<bool, String> {
        let g = gpu();
        let ready = { let l = g.lock(); l.frames[l.now()].ready[slot] };
        if self.sync.2 != 0 { self.made = None; }
        self.sync = (Sync::Newest, false, 0);
        if (self.chain == 0 || self.made != Some((Sync::Newest, false, alone())) || self.free && self.size != self.room)
            && !self.make()? { return Ok(false); }
        let mut n = 0;
        match g.d.vkAcquireNextImageKHR(g.dev, self.chain, 0, ready, 0, &mut n) {
            1 | 2 => return Ok(false), // VK_NOT_READY or VK_TIMEOUT
            VK_ERROR_OUT_OF_DATE_KHR => { self.made = None; return Ok(false); }
            r => ok(r, "acquiring a split-screen image")?,
        }
        self.copy(n, Flat { image: src.image, w: src.w, h: src.h, tex: src.tex })?;
        g.submit(Some(ready), Some((self.done[n as usize], 0)), false)?;
        self.present(n)?;
        Ok(true)
    }

    pub(crate) fn retire(mut self) {
        let g = gpu();
        g.idle();
        for sem in self.done.drain(..) { g.d.vkDestroySemaphore(g.dev, sem, null()); }
        if self.chain != 0 { g.d.vkDestroySwapchainKHR(g.dev, self.chain, null()); }
        g.i.vkDestroySurfaceKHR(g.vk, self.s, null());
    }
}
