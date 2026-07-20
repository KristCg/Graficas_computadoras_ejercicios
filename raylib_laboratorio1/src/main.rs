mod framebuffer;
mod poligons;

use raylib::prelude::*;
use crate::framebuffer::Framebuffer;
use crate::poligons::{dibujar_poligono, rellenar_poligono};

const ANCHO: i32 = 1000;
const ALTO: i32 = 500;
const COLOR_FONDO: Color = Color::WHITE;
const COLOR_LINEA: Color = Color::BLACK;
const COLOR_RELLENO: Color = Color::LIGHTBLUE;

fn main(){

    let mut framebuffer = Framebuffer::new(ANCHO, ALTO, COLOR_FONDO);

    //Dibujar poligono 1
    let vertices_poligono1 = [
        (165, 380), (185, 360), (180, 330), (207, 345), (233, 330),
        (230, 360), (250, 380), (220, 385), (205, 410), (193, 383)
    ];
    rellenar_poligono(&mut framebuffer, &[&vertices_poligono1], COLOR_RELLENO);
    dibujar_poligono(&mut framebuffer, &vertices_poligono1, COLOR_LINEA);

    //Dibujar poligono 2
    let vertices_poligono2 = [
        (321, 335), (288, 286), (339, 251), (374, 302)
    ];
    rellenar_poligono(&mut framebuffer, &[&vertices_poligono2], COLOR_RELLENO);
    dibujar_poligono(&mut framebuffer, &vertices_poligono2, COLOR_LINEA);

    //Dibujar poligono 3
    let vertices_poligono3 = [
        (377, 249), (411, 197), (436, 249)
    ];
    rellenar_poligono(&mut framebuffer, &[&vertices_poligono3], COLOR_RELLENO);
    dibujar_poligono(&mut framebuffer, &vertices_poligono3, COLOR_LINEA);

    //Dibujar poligono 4
    let vertices_poligono4 = [
        (413, 177), (448, 159), (502, 88), (553, 53), (535, 36),
        (676, 37), (660, 52), (750, 145), (761, 179), (672, 192),
        (659, 214), (615, 214), (632, 230), (580, 230), (597, 215),
        (552, 214), (517, 144), (466, 180)
    ];
    //Dibujar poligono 5 
    let vertices_poligono5 = [
        (682, 175), (708, 120), (735, 148), (739, 170)
    ];

    rellenar_poligono(&mut framebuffer, &[&vertices_poligono4, &vertices_poligono5], COLOR_RELLENO);
    dibujar_poligono(&mut framebuffer, &vertices_poligono4, COLOR_LINEA);
    dibujar_poligono(&mut framebuffer, &vertices_poligono5, COLOR_LINEA);

    framebuffer.export("poligonos.png");
}