//! Encoder GIF89a animado con LZW, escrito con la libreria estandar.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::Path;

pub struct GifWriter<W: Write> {
    out: W,
    width: u16,
    height: u16,
    min_code_size: u8,
}

impl GifWriter<BufWriter<File>> {
    /// `palette` son colores 0xRRGGBB; su tamano debe ser potencia de dos
    /// entre 2 y 256. `delay` esta en centesimas de segundo.
    pub fn create(path: &Path, width: u16, height: u16, palette: &[u32]) -> Result<Self> {
        let out = BufWriter::new(File::create(path)?);
        let mut w = GifWriter {
            out,
            width,
            height,
            min_code_size: 2,
        };
        w.write_header(palette)?;
        Ok(w)
    }
}

impl<W: Write> GifWriter<W> {
    fn write_header(&mut self, palette: &[u32]) -> Result<()> {
        let bits = (palette.len().max(2) as f32).log2().ceil() as u8;
        self.min_code_size = bits.max(2);
        let table_len = 1usize << self.min_code_size;

        self.out.write_all(b"GIF89a")?;
        self.out.write_all(&self.width.to_le_bytes())?;
        self.out.write_all(&self.height.to_le_bytes())?;
        // Tabla global presente, 8 bits de resolucion, tamano de tabla.
        self.out.write_all(&[0x80 | 0x70 | (self.min_code_size - 1), 0, 0])?;

        for i in 0..table_len {
            let c = palette.get(i).copied().unwrap_or(0);
            self.out
                .write_all(&[(c >> 16) as u8, (c >> 8) as u8, c as u8])?;
        }

        // Extension NETSCAPE2.0: repetir para siempre.
        self.out.write_all(&[0x21, 0xFF, 0x0B])?;
        self.out.write_all(b"NETSCAPE2.0")?;
        self.out.write_all(&[0x03, 0x01, 0x00, 0x00, 0x00])
    }

    /// Agrega un frame de indices de paleta (uno por pixel).
    pub fn frame(&mut self, indices: &[u8], delay_cs: u16) -> Result<()> {
        self.out.write_all(&[0x21, 0xF9, 0x04, 0x00])?;
        self.out.write_all(&delay_cs.to_le_bytes())?;
        self.out.write_all(&[0x00, 0x00])?;

        self.out.write_all(&[0x2C, 0, 0, 0, 0])?;
        self.out.write_all(&self.width.to_le_bytes())?;
        self.out.write_all(&self.height.to_le_bytes())?;
        self.out.write_all(&[0x00])?;

        self.out.write_all(&[self.min_code_size])?;
        let data = lzw(indices, self.min_code_size as u32);
        for chunk in data.chunks(255) {
            self.out.write_all(&[chunk.len() as u8])?;
            self.out.write_all(chunk)?;
        }
        self.out.write_all(&[0x00])
    }

    pub fn finish(mut self) -> Result<()> {
        self.out.write_all(&[0x3B])?;
        self.out.flush()
    }
}

struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl BitWriter {
    fn new() -> Self {
        BitWriter {
            out: Vec::new(),
            acc: 0,
            bits: 0,
        }
    }

    fn push(&mut self, code: u16, size: u32) {
        self.acc |= (code as u32) << self.bits;
        self.bits += size;
        while self.bits >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }

    fn flush(&mut self) {
        if self.bits > 0 {
            self.out.push(self.acc as u8);
            self.acc = 0;
            self.bits = 0;
        }
    }
}

fn lzw(data: &[u8], min_code_size: u32) -> Vec<u8> {
    let clear = 1u16 << min_code_size;
    let end = clear + 1;

    let mut dict: HashMap<(u16, u8), u16> = HashMap::new();
    let mut code_size = min_code_size + 1;
    let mut next_code = end + 1;
    let mut bw = BitWriter::new();

    bw.push(clear, code_size);

    let mut prefix: Option<u16> = None;
    for &byte in data {
        let Some(p) = prefix else {
            prefix = Some(byte as u16);
            continue;
        };
        if let Some(&code) = dict.get(&(p, byte)) {
            prefix = Some(code);
            continue;
        }
        bw.push(p, code_size);
        if next_code < 4096 {
            dict.insert((p, byte), next_code);
            next_code += 1;
            if next_code > (1 << code_size) && code_size < 12 {
                code_size += 1;
            }
        } else {
            bw.push(clear, code_size);
            dict.clear();
            code_size = min_code_size + 1;
            next_code = end + 1;
        }
        prefix = Some(byte as u16);
    }

    if let Some(p) = prefix {
        bw.push(p, code_size);
    }
    bw.push(end, code_size);
    bw.flush();
    bw.out
}
