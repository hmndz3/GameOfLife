//! Paleta indexada compartida por el render en pantalla y el encoder GIF.
//!
//! Indice 0 = fondo, 1..=16 = celulas vivas segun su edad (cian recien
//! nacida -> dorado si lleva mucho viva), 17..=28 = rastro de las que
//! acaban de morir.

pub const BACKGROUND: u8 = 0;
pub const ALIVE_STEPS: usize = 16;
pub const DECAY_STEPS: u8 = 12;

/// Edad (en frames) a la que una celula llega al color mas viejo.
pub const AGE_TO_GOLD: u16 = 60;

const ALIVE: [u32; ALIVE_STEPS] = [
    0xC9FFF8, 0x8FF3E8, 0x5FE0D8, 0x3FC7D4, 0x33A8CE, 0x3B87C6, 0x4A66BE, 0x5B4CB0, 0x6E45A0,
    0x85428D, 0x9C447A, 0xB24C67, 0xC55B55, 0xD67247, 0xE28E3D, 0xEBAE39,
];

const TRAIL: [u32; DECAY_STEPS as usize] = [
    0x3B2A56, 0x35264E, 0x2F2246, 0x2A1E3F, 0x241B38, 0x1F1731, 0x1A142A, 0x161124, 0x120F1E,
    0x0E0C18, 0x0B0A13, 0x09090F,
];

pub const BACKGROUND_RGB: u32 = 0x070910;

/// Tabla de colores completa. El tamano es potencia de dos porque el GIF
/// lo exige para la tabla global.
pub fn table() -> Vec<u32> {
    let mut t = Vec::with_capacity(32);
    t.push(BACKGROUND_RGB);
    t.extend_from_slice(&ALIVE);
    t.extend_from_slice(&TRAIL);
    while t.len() < 32 {
        t.push(BACKGROUND_RGB);
    }
    t
}

/// Indice de una celula viva segun cuantos frames lleva viva. La curva es
/// de raiz cuadrada para que los primeros turnos ya muestren color.
pub fn alive_index(age: u16) -> u8 {
    let t = age.saturating_sub(1) as f32 / AGE_TO_GOLD as f32;
    let step = (t.sqrt() * (ALIVE_STEPS - 1) as f32) as usize;
    1 + step.min(ALIVE_STEPS - 1) as u8
}

/// Indice del rastro de una celula muerta. `decay` va de DECAY_STEPS a 1.
pub fn trail_index(decay: u8) -> u8 {
    let step = (DECAY_STEPS - decay.min(DECAY_STEPS)) as usize;
    1 + ALIVE_STEPS as u8 + step.min(DECAY_STEPS as usize - 1) as u8
}
