//! Patron inicial: "Mandala de Gliders".
//!
//! Anillos concentricos de organismos alrededor de un pulsar central, con
//! cuatro canones de Gosper en las esquinas disparando hacia adentro. Como
//! el tablero es toroidal, las naves que salen por un borde regresan por el
//! opuesto y la mandala se deshace en un caos simetrico.

use std::f32::consts::{FRAC_PI_4, TAU};

use crate::life::Life;
use crate::organisms::*;

pub const WIDTH: usize = 160;
pub const HEIGHT: usize = 100;
pub const SCALE: usize = 6;

const CX: f32 = WIDTH as f32 / 2.0;
const CY: f32 = HEIGHT as f32 / 2.0;

/// Coloca un patron centrado en (cx, cy).
fn centered(life: &mut Life, p: &Pattern, cx: f32, cy: f32, o: Orient) {
    let (w, h) = match o {
        Orient::R90 | Orient::R270 | Orient::M90 | Orient::M270 => (p.height(), p.width()),
        _ => (p.width(), p.height()),
    };
    life.spawn(p, cx as i32 - w as i32 / 2, cy as i32 - h as i32 / 2, o);
}

/// Recorre `count` posiciones repartidas sobre una elipse.
fn ring(count: usize, rx: f32, ry: f32, phase: f32, mut f: impl FnMut(usize, f32, f32, f32)) {
    for i in 0..count {
        let a = phase + i as f32 * TAU / count as f32;
        f(i, CX + rx * a.cos(), CY + ry * a.sin(), a);
    }
}

/// Orientacion de un glider para que viaje hacia el centro.
fn inward(angle: f32) -> Orient {
    match (angle.cos() <= 0.0, angle.sin() <= 0.0) {
        (true, true) => Orient::R0,
        (false, true) => Orient::R90,
        (false, false) => Orient::R180,
        (true, false) => Orient::R270,
    }
}

pub fn seed(life: &mut Life) {
    let (w, h) = (WIDTH as i32, HEIGHT as i32);

    // Nucleo: pulsar rodeado de pentadecathlons en cruz.
    centered(life, &PULSAR, CX, CY, Orient::R0);
    centered(life, &PENTADECATHLON, CX - 26.0, CY, Orient::R90);
    centered(life, &PENTADECATHLON, CX + 26.0, CY, Orient::R90);
    centered(life, &PENTADECATHLON, CX, CY - 17.0, Orient::R0);
    centered(life, &PENTADECATHLON, CX, CY + 17.0, Orient::R0);

    // Anillo 1: osciladores cortos.
    let short = [&BEACON, &TOAD, &BLINKER, &TOAD];
    ring(8, 34.0, 22.0, 0.0, |i, x, y, _| {
        centered(life, short[i % short.len()], x, y, Orient::R0);
    });

    // Anillo 2: pulsares en las diagonales, still lifes entre ellos.
    let garden = [&BEEHIVE, &LOAF, &BOAT, &TUB, &SHIP, &POND, &BLOCK];
    ring(12, 52.0, 33.0, FRAC_PI_4, |i, x, y, _| {
        if i % 3 == 0 {
            centered(life, &PULSAR, x, y, Orient::R0);
        } else {
            centered(life, garden[i % garden.len()], x, y, Orient::R0);
        }
    });

    // Anillo 3: gliders apuntando al centro, alternados con still lifes.
    ring(16, 66.0, 42.0, FRAC_PI_4 / 2.0, |i, x, y, a| {
        if i % 2 == 0 {
            centered(life, &GLIDER, x, y, inward(a));
        } else {
            centered(life, garden[i % garden.len()], x, y, Orient::R0);
        }
    });

    // Canones en las esquinas, girados para converger en el centro.
    life.spawn(&GOSPER_GUN, 1, 1, Orient::R0);
    life.spawn(&GOSPER_GUN, w - 37, h - 10, Orient::R180);
    life.spawn(&GOSPER_GUN, w - 10, 1, Orient::R90);
    life.spawn(&GOSPER_GUN, 1, h - 37, Orient::R270);

    // Convoy de naves cruzando por los bordes horizontales.
    life.spawn(&HWSS, 52, 0, Orient::R0);
    life.spawn(&MWSS, 72, 0, Orient::R0);
    life.spawn(&LWSS, 90, 0, Orient::R0);
    life.spawn(&HWSS, 52, h - 5, Orient::M0);
    life.spawn(&MWSS, 72, h - 5, Orient::M0);
    life.spawn(&LWSS, 90, h - 5, Orient::M0);

    // Matusalenes: siembran el caos que termina de llenar la pantalla.
    life.spawn(&ACORN, 76, 38, Orient::R0);
    life.spawn(&R_PENTOMINO, 79, 60, Orient::R0);
    life.spawn(&DIEHARD, 40, 12, Orient::R0);
    life.spawn(&DIEHARD, w - 48, h - 15, Orient::M0);
}
