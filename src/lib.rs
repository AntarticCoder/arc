pub mod math;
pub mod rigidbody;
pub mod world;

pub use math::{Vec2, Vec3};
pub use rigidbody::Rigidbody;
pub use world::World;

pub fn say_hi() {
    println!("Hi!!!");
}
