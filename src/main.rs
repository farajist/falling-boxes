extern crate sdl2;
extern crate boxdd;

use sdl2::event::Event;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::rect::{Rect};
use std::f32::consts::PI;
use std::path::Path;
use std::time::Duration;

use boxdd::{shapes, BodyBuilder, BodyType, ShapeDef, Vec2, World, WorldDef};

const M2P: f32 = 20.0;
const P2M: f32 = 1.0 / M2P;
const WINDOW_HEIGHT: u32 = 600;
const WINDOW_WIDTH: u32 = 800;

pub fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let _image_context = sdl2::image::init(InitFlag::PNG | InitFlag::JPG)?;

    let def = WorldDef::builder()
                        .gravity(Vec2::new(0.0, 9.8))
                        .enable_continuous(true)
                        .hit_event_threshold(0.2)
                        .worker_count(1)
                        .build();

    let mut world = World::new(def).unwrap();


    let window = video_subsystem
        .window("falling boxes", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .opengl()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let sprite_tile_size: (u32, u32) = (64, 64);
    let ground_tile_size: (u32, u32) = (64, 64);

    let texture_creator = canvas.texture_creator();
    let box_texture = texture_creator.load_texture(Path::new("assets/box.png"))?;
    let ground_texture: sdl2::render::Texture<'_> = texture_creator.load_texture(Path::new("assets/ground.png"))?;

    let mut event_pump = sdl_context.event_pump()?;


    let ground = world.create_body_id(BodyBuilder::new().position([400.0 * P2M, 536.0 * P2M]).build());
    let _ = world.create_polygon_shape_for(
        ground, 
        &ShapeDef::builder().density(1.0).build(),
        &shapes::box_polygon((WINDOW_WIDTH as f32 / 2.0) * P2M, (ground_tile_size.1 as f32 / 2.0) * P2M)
    );



    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::MouseButtonUp { timestamp, window_id, which, mouse_btn, clicks, x, y } => {
                    if mouse_btn == MouseButton::Left {
                        let body_id = world.create_body_id(BodyBuilder::new().body_type(BodyType::Dynamic).enable_sleep(false).position([(x as f32) * P2M, (y as f32) * P2M]).build());
                        let shape_def = ShapeDef::builder().density(1.0).build();
                        let poly_box = shapes::box_polygon( P2M * 32.0, P2M * 32.0);
                        let _shape_id = world.create_polygon_shape_for(body_id, &shape_def, &poly_box);
                    }
                }
                _ => {}
            }
        }
        canvas.clear();
        
        for x in 0..25 {
            let ground_rect = Rect::new((x * ground_tile_size.0) as i32, (WINDOW_HEIGHT - ground_tile_size.1) as i32, ground_tile_size.0, ground_tile_size.1);
            let _ = canvas.copy_ex(&ground_texture, None, ground_rect, 0.0, None, false, false);
        }

        // canvas.present();
        world.step(1.0/30.0, 8);
        
        world.with_body_events(|it| {
            for e in it {
                let new_rect = Rect::new((e.transform.p.x * M2P) as i32, (e.transform.p.y * M2P) as i32, sprite_tile_size.0, sprite_tile_size.1);
                // TODO: find and use b2's angle util
                let angle = e.transform.q.s.atan2(e.transform.q.c) * (180.0 / PI);
                let _ = canvas.copy_ex(&box_texture, None, new_rect, angle as f64, None, false, false);
            }
        });
        
        canvas.present();
       
        
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 30));
    }

    Ok(())
}