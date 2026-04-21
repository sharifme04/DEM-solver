/// A rigid wall segment defined by two endpoints.
/// Normal points inward (toward the silo interior).
#[derive(Clone, Debug)]
pub struct Wall {
    pub x1: f64, pub y1: f64,
    pub x2: f64, pub y2: f64,
    /// Inward unit normal.
    pub nx: f64,
    pub ny: f64,
    /// Vertical velocity (for moving walls).
    pub yvel: f64,
    pub active: bool,
}

impl Wall {
    /// Create a wall from (x1,y1) to (x2,y2).
    /// `inward_side`: +1 if normal should point left of (p2−p1), −1 for right.
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64, inward_side: f64) -> Self {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx*dx + dy*dy).sqrt();
        // Perpendicular (left normal = (−dy, dx))
        let nx = inward_side * (-dy / len);
        let ny = inward_side * ( dx / len);
        Wall { x1, y1, x2, y2, nx, ny, yvel: 0.0, active: true }
    }

    /// Signed distance from a point (px, py) to this wall segment (positive = inward).
    /// Uses infinite-line projection; clamped later at endpoints for accuracy.
    pub fn signed_distance(&self, px: f64, py: f64) -> f64 {
        // Line direction
        let ex = self.x2 - self.x1;
        let ey = self.y2 - self.y1;
        // Vector from start to point
        let dpx = px - self.x1;
        let dpy = py - self.y1;
        // Signed distance along inward normal
        self.nx * dpx + self.ny * dpy
    }

    /// Move wall vertically by yvel * dt.
    pub fn step(&mut self, dt: f64) {
        self.y1 += self.yvel * dt;
        self.y2 += self.yvel * dt;
    }
}
