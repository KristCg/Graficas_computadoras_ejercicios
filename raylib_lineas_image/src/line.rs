use raylib::prelude::*;
use crate::framebuster::Framebuster;

///Ecuación de la recta
pub fn dibujar_linea_ecuacion(
    framebuster: &mut Framebuster,
    start: (i32, i32),
    end: (i32, i32),
    color: Color,
) {
    let (x0, y0) = start;
    let (x1, y1) = end;

    let m: f32 = (y1 - y0) as f32 / (x1 - x0) as f32;

    let (xi, xf) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    let (y_base, x_base) = if x0 <= x1 { (y0, x0) } else { (y1, x1) };

    for x in xi..=xf {
        let y = m * (x - x_base) as f32 + y_base as f32;
        framebuster.set_pixel(x, y.round() as i32, color);
    }
}

///DDA 
pub fn dibujar_linea_dda(
    framebuster: &mut Framebuster,
    start: (i32, i32),
    end: (i32, i32),
    color: Color,
) {
    let (x0, y0) = start;
    let (x1, y1) = end;

    let dx = x1 - x0;
    let dy = y1 - y0;
    let pasos = dx.abs().max(dy.abs());

    let inc_x = dx as f32 / pasos as f32;
    let inc_y = dy as f32 / pasos as f32;

    let mut x = x0 as f32;
    let mut y = y0 as f32;

    for _ in 0..=pasos {
        framebuster.set_pixel(x.round() as i32, y.round() as i32, color);
        x += inc_x;
        y += inc_y;
    }
}

///Bresenham
pub fn dibujar_linea_bresenham(
    framebuster: &mut Framebuster,
    start: (i32, i32),
    end: (i32, i32),
    color: Color,
) {
    let (x0, y0) = start;
    let (x1, y1) = end;

    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut error = dx - dy;

    let mut x = x0;
    let mut y = y0;

    loop {
        framebuster.set_pixel(x, y, color);

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * error;

        if e2 > -dy {
            error -= dy;
            x += sx;
        }

        if e2 < dx {
            error += dx;
            y += sy;
        }
    }
}