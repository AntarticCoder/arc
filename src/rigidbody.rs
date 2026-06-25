use crate::math::{Vec3};

#[derive(Copy, Clone, Debug)]
pub struct RigidbodyHandle(pub usize);

#[derive(Clone, Copy)]
pub struct Rigidbody {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub force: Vec3,

    pub mass: f32
}

impl Rigidbody {
    pub fn new(pos: Vec3, mass: f32) -> Self {
        Rigidbody {
            position: pos,
            velocity: Vec3::new_zero(),
            acceleration: Vec3::new_zero(),
            force: Vec3::new_zero(),

            mass: mass
        }
    }
}