/// A 2D disc particle.
#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f64,     // position [m]
    pub y: f64,
    pub vx: f64,    // velocity [m/s]
    pub vy: f64,
    pub fx: f64,    // force accumulator [N]
    pub fy: f64,
    pub radius: f64,
    pub mass: f64,
    pub active: bool,
}

impl Particle {
    pub fn new(x: f64, y: f64, radius: f64, density: f64) -> Self {
        let area = std::f64::consts::PI * radius * radius;
        Particle {
            x, y,
            vx: 0.0, vy: 0.0,
            fx: 0.0, fy: 0.0,
            radius,
            mass: density * area,
            active: true,
        }
    }

    /// Reset force accumulators before each step.
    pub fn reset_forces(&mut self) {
        self.fx = 0.0;
        self.fy = 0.0;
    }
}
