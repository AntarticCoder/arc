pub struct Vec2 {
    pub x: f32,
    pub y: f32
}

impl Vec2 {
    pub fn new_zero() -> Vec2 {
        Vec2 { x: 0.0, y: 0.0 }
    }

     pub fn new_value(v: f32) -> Vec2 {
        Vec2 { x: v, y: v }
    }

    pub fn new_xy(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
}