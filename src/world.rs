use crate::{math::Vec3, rigidbody::{Rigidbody, RigidbodyHandle}};

const GRAVITY_CONSTANT: f32 = -9.81;

pub struct World {
    rigidbodies: Vec<Rigidbody>
}

impl World {
    pub fn new() -> Self {
        World {
            rigidbodies: Vec::new()
        }
    }

    pub fn add_rigidbody(&mut self, rb: Rigidbody) -> RigidbodyHandle {
        let id = self.rigidbodies.len();
        self.rigidbodies.push(rb);

        RigidbodyHandle(id)
    }

    pub fn get_rigidbody(&mut self, rbh: RigidbodyHandle) -> &Rigidbody {
        &self.rigidbodies[rbh.0]
    }

    pub fn get_rigidbody_mut(&mut self, rbh: RigidbodyHandle) -> &mut Rigidbody {
        &mut self.rigidbodies[rbh.0]
    }

    pub fn integrate(&mut self, delta: f32) {
        for rb in &mut self.rigidbodies {
            rb.force.y = rb.mass * GRAVITY_CONSTANT;

            rb.acceleration = rb.force / rb.mass;
            rb.velocity += rb.acceleration * delta;
            rb.position += rb.velocity * delta;
            rb.position += rb.acceleration * delta * delta * 0.5;

            rb.force = Vec3::new_zero();
        }
    }
}