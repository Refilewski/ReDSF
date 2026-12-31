/// Physical events supplied to the original dare goals, once per simulation tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct DareTelemetry {
    pub speed: f64,
    pub drift: bool,
    pub jump: bool,
    pub distance: f64,
    pub overtakes: u32,
    pub collision: f64,
    pub offroad_wheels: u32,
}
