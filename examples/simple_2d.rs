use macroquad::prelude::*;
use arc::{Rigidbody, World, Vec3};

const FIXED_DT: f32 = 1.0 / 60.0;

#[macroquad::main("BasicShapes")]
async fn main() {
    let rb = Rigidbody::new(Vec3::new_xy(100.0, 100.0), 0.00005);
    let mut world = World::new();
    let rb_handle = world.add_rigidbody(rb);

    let mut accumulator = 0.0;
    loop {
        let frame_dt = get_frame_time().min(0.25); // avoid huge jumps
        accumulator += frame_dt;

        while accumulator >= FIXED_DT {
            world.integrate(FIXED_DT);
            accumulator -= FIXED_DT;
        }

        clear_background(LIGHTGRAY);

        let ref_rb = world.get_rigidbody(rb_handle);

        draw_rectangle(
            ref_rb.position.x,
            screen_height() - ref_rb.position.y,
            60.0, 
            60.0, 
            RED
        );

        draw_text("HELLO", 20.0, 20.0, 30.0, DARKGRAY);

        next_frame().await
    }
}