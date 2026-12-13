// Shapes for the Done 11 check: café ✓ (multi-byte, so byte and char offsets differ).
pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
}

pub fn make_circle() -> Circle {
    Circle { radius: 1.0 }
}

pub fn draw() {}
