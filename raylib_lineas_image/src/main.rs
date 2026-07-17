mod framebuster;
mod line;

use raylib::prelude::*;
use framebuster::Framebuster;
use line::{dibujar_linea_bresenham, dibujar_linea_dda, dibujar_linea_ecuacion};

const ANCHO: i32 = 400;
const ALTO: i32 = 400;
const COLOR_FONDO: Color = Color::WHITE;
const COLOR_LINEA: Color = Color::BLACK;

fn main() {
    let start = (50, 50);
    let end = (350, 250);

    // Ecuacion de la recta
    let mut fb_ecuacion = Framebuster::new(ANCHO, ALTO, COLOR_FONDO);
    dibujar_linea_ecuacion(&mut fb_ecuacion, start, end, COLOR_LINEA);
    let nombre_ecuacion = "linea_ecuacion.png";
    fb_ecuacion.export(nombre_ecuacion);

    //DDA
    let mut fb_dda = Framebuster::new(ANCHO, ALTO, COLOR_FONDO);
    dibujar_linea_dda(&mut fb_dda, start, end, COLOR_LINEA);
    let nombre_dda = "linea_dda.png";
    fb_dda.export(nombre_dda);

    //Bresenham 
    let mut fb_bresenham = Framebuster::new(ANCHO, ALTO, COLOR_FONDO);
    dibujar_linea_bresenham(&mut fb_bresenham, start, end, COLOR_LINEA);
    let nombre_bresenham = "linea_bresenham.png";
    fb_bresenham.export(nombre_bresenham);

}