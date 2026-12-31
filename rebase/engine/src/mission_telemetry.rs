use super::*;
use dsf::missions::DareTelemetry;

impl Game {
    pub(super) fn dare_telemetry(&self) -> DareTelemetry {
        let c = &self.car;
        let speed = len(c.vel);
        let horizontal = c.vel[0].hypot(c.vel[2]);
        let angle = if horizontal > 0.01 {
            ((c.vel[0]*c.z[0] + c.vel[2]*c.z[2]) / horizontal).clamp(-1., 1.).acos().to_degrees()
        } else { 0. };
        let offroad_wheels = if let Some(roads) = &self.roads {
            if let Some(road) = roads.under(c.pos) {
                c.wheels.iter().filter(|w| {
                    let p = w.spot.or(w.contact).unwrap_or(c.pos);
                    roads.room(road, p).is_none_or(|d| d > 0.)
                }).count() as u32
            } else { c.wheels.len() as u32 }
        } else { 0 };
        let overtakes = self.traffic.cars.iter().filter(|o| {
            let d = sub(c.pos, o.pos);
            if d[1].abs() > 3. || dot(o.z, c.z) < 0.707 { return false; }
            let side = dot(d, o.x).abs();
            let now = dot(d, o.z);
            let before = now - dot(sub(c.vel, o.vel()), o.z) * STEP;
            side < 6. && before <= 0. && now > 0. && dot(c.vel, c.z) > 1.
        }).count() as u32;
        DareTelemetry {
            speed, drift: c.down > 0 && speed > 13. && (10. ..=90.).contains(&angle),
            jump: c.down == 0 && c.y[1] > 0.5,
            distance: speed * STEP, overtakes,
            collision: c.blows.iter().filter(|b| !b.3).map(|b| b.2 * c.mass).fold(0f64, f64::max),
            offroad_wheels,
        }
    }
}
