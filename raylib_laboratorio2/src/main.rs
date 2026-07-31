use framebuffer::Framebuffer;
use raylib::prelude::*;
use std::thread;
use std::time::Duration;

mod framebuffer;
mod patterns;

const FB_WIDTH: i32 = 200;
const FB_HEIGHT: i32 = 150;
const WINDOW_WIDTH: i32 = 1000;
const WINDOW_HEIGHT: i32 = 750;

fn is_alive(fb: &Framebuffer, x: i32, y: i32) -> bool {
    fb.get_color(x, y) == Color::WHITE
}

pub fn count_alive_neighbors(fb: &Framebuffer, x: usize, y: usize) -> usize {
    let mut count = 0;

    for dy in [-1, 0, 1] {
        for dx in [-1, 0, 1] {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = (x as isize + dx).rem_euclid(fb.width as isize) as usize;
            let ny = (y as isize + dy).rem_euclid(fb.height as isize) as usize;

            if is_alive(fb, nx as i32, ny as i32) {
                count += 1;
            }
        }
    }
    count
}

fn render(current: &Framebuffer, next: &mut Framebuffer) {
    for y in 0..current.height {
        for x in 0..current.width {
            let alive = is_alive(current, x, y);
            let neighbors = count_alive_neighbors(current, x as usize, y as usize);

            let will_be_alive = matches!((alive, neighbors), (true, 2) | (true, 3) | (false, 3));

            let color = if will_be_alive {
                Color::WHITE
            } else {
                current.background_color
            };
            next.point(x, y, color);
        }
    }
}

fn setup_initial_pattern(fb: &mut Framebuffer) {
    patterns::gosper_glider_gun(fb, 5, 5);
    patterns::pulsar(fb, 60, 10);
    patterns::pentadecathlon(fb, 90, 40);
    patterns::lwss(fb, 5, 70);
    patterns::lwss(fb, 20, 90);
    patterns::glider(fb, 150, 10);
    patterns::glider(fb, 160, 100);
    patterns::blinker(fb, 100, 100);
    patterns::toad(fb, 110, 110);
    patterns::beacon(fb, 130, 110);
    patterns::r_pentomino(fb, 160, 60);
    patterns::diehard(fb, 30, 120);
    patterns::acorn(fb, 170, 130);
    patterns::puffer_train(fb, 50, 50);
}

fn main() {
    let (mut window, raylib_thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .build();

    window.set_target_fps(60);

    let mut current = Framebuffer::new(FB_WIDTH, FB_HEIGHT, Color::BLACK);
    setup_initial_pattern(&mut current);

    while !window.window_should_close() {
        let mut next = Framebuffer::new(FB_WIDTH, FB_HEIGHT, Color::BLACK);
        render(&current, &mut next);
        current = next;

        current.swap_buffers(&mut window, &raylib_thread);

        thread::sleep(Duration::from_millis(80));
    }
}