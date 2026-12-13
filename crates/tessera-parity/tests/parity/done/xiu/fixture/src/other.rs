use crate::shapes::Circle;

pub fn draw() {}

pub fn helper() -> u8 {
    1
}

pub fn wrap() -> u8 {
    helper() + 1
}

pub fn unit_circle() -> Circle {
    Circle { radius: 1.0 }
}
