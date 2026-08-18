//! Framebuffer propio. Toda la escritura pasa por `point`.

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    buffer: Vec<u32>,
    current: u32,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize, background: u32) -> Self {
        Framebuffer {
            width,
            height,
            buffer: vec![background; width * height],
            current: 0xFFFFFF,
        }
    }

    pub fn set_current_color(&mut self, color: u32) {
        self.current = color;
    }

    /// Unica funcion de escritura del framebuffer.
    pub fn point(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let w = self.width;
            self.buffer[y * w + x] = self.current;
        }
    }

    pub fn get_color(&self, x: usize, y: usize) -> u32 {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x]
        } else {
            0
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.buffer.fill(color);
    }

    /// Copia el framebuffer a un destino `scale` veces mas grande.
    /// Asi la ventana puede ser mucho mayor que la resolucion del juego.
    pub fn blit_scaled(&self, dst: &mut [u32], scale: usize) {
        let dst_w = self.width * scale;
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.buffer[y * self.width + x];
                for oy in 0..scale {
                    let row = (y * scale + oy) * dst_w + x * scale;
                    dst[row..row + scale].fill(color);
                }
            }
        }
    }
}
