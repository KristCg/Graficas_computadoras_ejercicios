use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

//Función para dibujar una línea utilizando el algoritmo de Bresenham
pub fn dibujar_linea_bresenham(
    framebuffer: &mut Framebuffer, 
    start: (i32, i32), 
    end: (i32, i32), 
    color: Color
){
    let (x0, y0) = start;
    let (x1, y1) = end;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut x = x0;
    let mut y = y0;

    loop {
        framebuffer.set_pixel(x, y, color);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

//Función para dibujar un polígono utilizando el algoritmo de Bresenham
pub fn dibujar_poligono(
    framebuffer: &mut Framebuffer, 
    vertices: &[(i32, i32)], 
    color: Color
) {
    let n = vertices.len();
    for i in 0..n {
        let start = vertices[i];
        let end = vertices[(i + 1) % n];
        dibujar_linea_bresenham(framebuffer, start, end, color);
    }
}

//Funcion pintar poligonos
pub fn rellenar_poligono(
    framebuffer: &mut Framebuffer,
    contornos: &[&[(i32, i32)]],
    color: Color
) {
    let mut aristas: Vec<((i32, i32), (i32, i32))> = Vec::new();
    let mut y_min = i32::MAX;
    let mut y_max = i32::MIN;

    for contorno in contornos {
        let n = contorno.len();
        if n < 3 {
            continue; // Un polígono debe tener al menos 3 vértices
        }

        for i in 0..n {
            let start = contorno[i];
            let end = contorno[(i + 1) % n];
            aristas.push((start, end));
            y_min = y_min.min(start.1).min(end.1);
            y_max = y_max.max(start.1).max(end.1);
        }
    }
    if aristas.is_empty() {
        return; // No hay aristas para procesar
    }

    for y in y_min..=y_max {
        let mut intersecciones: Vec<i32> = Vec::new();

        for &(start, end) in &aristas {
            if (start.1 <= y && end.1 > y) || (end.1 <= y && start.1 > y) {
                let x = start.0 + (y - start.1) * (end.0 - start.0) / (end.1 - start.1);
                intersecciones.push(x);
            }
        }

        intersecciones.sort_unstable();

        for i in (0..intersecciones.len()).step_by(2) {
            if i + 1 < intersecciones.len() {
                let x_start = intersecciones[i];
                let x_end = intersecciones[i + 1];
                for x in x_start..=x_end {
                    framebuffer.set_pixel(x, y, color);
                }
            }
        }
    }
}