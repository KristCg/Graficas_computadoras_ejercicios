use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

fn draw_offsets(fb: &mut Framebuffer, ox: i32, oy: i32, offsets: &[(i32, i32)]) {
    for (dx, dy) in offsets {
        fb.point(ox + dx, oy + dy, Color::WHITE);
    }
}

pub fn glider(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn blinker(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(0, 0), (1, 0), (2, 0)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn toad(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn beacon(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (3, 2), (2, 3), (3, 3)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn pulsar(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let rows_outer = [2, 3, 4, 8, 9, 10];
    let cols_outer = [0, 5, 7, 12];
    let rows_inner = [0, 5, 7, 12];
    let cols_inner = [2, 3, 4, 8, 9, 10];

    let mut offsets = Vec::new();
    for &r in &rows_outer {
        for &c in &cols_outer {
            offsets.push((c, r));
        }
    }
    for &r in &rows_inner {
        for &c in &cols_inner {
            offsets.push((c, r));
        }
    }
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn lwss(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [
        (1, 0), (4, 0),
        (0, 1),
        (0, 2), (4, 2),
        (0, 3), (1, 3), (2, 3), (3, 3),
    ];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn pentadecathlon(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let mut offsets = Vec::new();
    for x in 0..10 {
        if x != 2 && x != 7 {
            offsets.push((x, 1));
        }
    }
    offsets.push((2, 0));
    offsets.push((7, 0));
    offsets.push((2, 2));
    offsets.push((7, 2));
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn r_pentomino(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn diehard(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(6, 0), (0, 1), (1, 1), (1, 2), (4, 2), (5, 2), (6, 2)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn acorn(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [(1, 0), (3, 1), (0, 2), (1, 2), (4, 2), (5, 2), (6, 2)];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn gosper_glider_gun(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets = [
        (0, 4), (0, 5), (1, 4), (1, 5),
        (10, 4), (10, 5), (10, 6),
        (11, 3), (11, 7),
        (12, 2), (12, 8),
        (13, 2), (13, 8),
        (14, 5),
        (15, 3), (15, 7),
        (16, 4), (16, 5), (16, 6),
        (17, 5),
        (20, 2), (20, 3), (20, 4),
        (21, 2), (21, 3), (21, 4),
        (22, 1), (22, 5),
        (24, 0), (24, 1), (24, 5), (24, 6),
        (34, 2), (34, 3),
        (35, 2), (35, 3),
    ];
    draw_offsets(fb, ox, oy, &offsets);
}

pub fn puffer_train(fb: &mut Framebuffer, ox: i32, oy: i32) {
    let offsets: &[(i32, i32)] = &[
        (0, 1), (0, 3), (1, 0), (2, 0), (3, 0), (3, 3), (4, 0), (4, 1), (4, 2),
        (8, 1), (8, 3), (9, 0), (10, 0), (11, 0), (11, 3), (12, 0), (12, 1), (12, 2),
        (5, 7), (6, 7), (7, 7), (5, 8), (8, 8), (5, 9), (5, 10), (6, 11)
    ];

    draw_offsets(fb, ox, oy, offsets);
}