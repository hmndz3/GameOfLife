//! Motor de Conway. El tablero es toroidal: los bordes se conectan con el
//! lado opuesto, asi las naves nunca se pierden.

use crate::organisms::{Orient, Pattern};
use crate::palette;

pub struct Life {
    pub width: usize,
    pub height: usize,
    pub generation: u64,
    cells: Vec<bool>,
    next: Vec<bool>,
    age: Vec<u16>,
    trail: Vec<u8>,
}

impl Life {
    pub fn new(width: usize, height: usize) -> Self {
        Life {
            width,
            height,
            generation: 0,
            cells: vec![false; width * height],
            next: vec![false; width * height],
            age: vec![0; width * height],
            trail: vec![0; width * height],
        }
    }

    pub fn reset(&mut self) {
        self.cells.fill(false);
        self.next.fill(false);
        self.age.fill(0);
        self.trail.fill(0);
        self.generation = 0;
    }

    pub fn population(&self) -> usize {
        self.cells.iter().filter(|c| **c).count()
    }

    fn wrap(v: i32, max: usize) -> usize {
        v.rem_euclid(max as i32) as usize
    }

    pub fn set_alive(&mut self, x: i32, y: i32) {
        let (x, y) = (Self::wrap(x, self.width), Self::wrap(y, self.height));
        let i = y * self.width + x;
        self.cells[i] = true;
        self.age[i] = 1;
        self.trail[i] = 0;
    }

    /// Coloca un organismo con su esquina superior izquierda en (x, y).
    pub fn spawn(&mut self, pattern: &Pattern, x: i32, y: i32, orient: Orient) {
        for (dx, dy) in pattern.cells(orient) {
            self.set_alive(x + dx as i32, y + dy as i32);
        }
    }

    pub fn is_alive(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }

    fn neighbors(&self, x: usize, y: usize) -> u8 {
        let mut count = 0;
        for dy in [self.height - 1, 0, 1] {
            for dx in [self.width - 1, 0, 1] {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = (x + dx) % self.width;
                let ny = (y + dy) % self.height;
                count += self.cells[ny * self.width + nx] as u8;
            }
        }
        count
    }

    /// Un turno: subpoblacion, supervivencia, sobrepoblacion, reproduccion.
    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let i = y * self.width + x;
                let n = self.neighbors(x, y);
                self.next[i] = if self.cells[i] {
                    n == 2 || n == 3
                } else {
                    n == 3
                };
            }
        }

        for i in 0..self.cells.len() {
            match (self.cells[i], self.next[i]) {
                (true, true) => self.age[i] = self.age[i].saturating_add(1),
                (false, true) => {
                    self.age[i] = 1;
                    self.trail[i] = 0;
                }
                (true, false) => {
                    self.age[i] = 0;
                    self.trail[i] = palette::DECAY_STEPS;
                }
                (false, false) => {
                    self.trail[i] = self.trail[i].saturating_sub(1);
                }
            }
        }

        std::mem::swap(&mut self.cells, &mut self.next);
        self.generation += 1;
    }

    /// Indice de paleta de una celda: viva (segun edad), rastro o fondo.
    pub fn color_index(&self, x: usize, y: usize) -> u8 {
        let i = y * self.width + x;
        if self.cells[i] {
            palette::alive_index(self.age[i])
        } else if self.trail[i] > 0 {
            palette::trail_index(self.trail[i])
        } else {
            palette::BACKGROUND
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organisms::*;

    fn live(life: &Life) -> Vec<(i32, i32)> {
        let mut v = Vec::new();
        for y in 0..life.height {
            for x in 0..life.width {
                if life.is_alive(x, y) {
                    v.push((x as i32, y as i32));
                }
            }
        }
        v
    }

    /// Devuelve el desplazamiento si tras `steps` turnos el patron es el
    /// mismo trasladado; None si se deformo.
    fn displacement(p: &Pattern, steps: usize) -> Option<(i32, i32)> {
        let mut life = Life::new(60, 60);
        life.spawn(p, 20, 20, Orient::R0);
        let before = live(&life);
        for _ in 0..steps {
            life.step();
        }
        let after = live(&life);
        if before.len() != after.len() {
            return None;
        }
        let d = (after[0].0 - before[0].0, after[0].1 - before[0].1);
        let shifted: Vec<_> = before.iter().map(|(x, y)| (x + d.0, y + d.1)).collect();
        (shifted == after).then_some(d)
    }

    #[test]
    fn naves_se_trasladan_sin_deformarse() {
        assert!(displacement(&GLIDER, 4).is_some_and(|d| d != (0, 0)));
        assert!(displacement(&LWSS, 4).is_some_and(|d| d != (0, 0)));
        assert!(displacement(&MWSS, 4).is_some_and(|d| d != (0, 0)));
        assert!(displacement(&HWSS, 4).is_some_and(|d| d != (0, 0)));
    }

    #[test]
    fn still_lifes_no_cambian() {
        for p in [&BLOCK, &BEEHIVE, &LOAF, &BOAT, &TUB, &SHIP, &POND] {
            assert_eq!(displacement(p, 1), Some((0, 0)), "{}", p.name);
        }
    }

    #[test]
    fn osciladores_vuelven_a_su_periodo() {
        for (p, period) in [
            (&BLINKER, 2usize),
            (&TOAD, 2),
            (&BEACON, 2),
            (&PULSAR, 3),
            (&PENTADECATHLON, 15),
        ] {
            assert_eq!(displacement(p, period), Some((0, 0)), "{}", p.name);
        }
    }

    #[test]
    fn el_canon_de_gosper_produce_gliders() {
        let mut life = Life::new(80, 80);
        life.spawn(&GOSPER_GUN, 5, 5, Orient::R0);
        let inicial = life.population();
        for _ in 0..60 {
            life.step();
        }
        assert!(life.population() > inicial, "el canon deberia crecer");
    }
}
