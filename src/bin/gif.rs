//! Genera life.gif con la misma simulacion que corre en la ventana.
//! Uso: cargo run --release --bin gif [frames] [salida]

use std::path::Path;

use game_of_life::gif::GifWriter;
use game_of_life::life::Life;
use game_of_life::palette;
use game_of_life::world::{self, HEIGHT, WIDTH};

const GIF_SCALE: usize = 3;
const DELAY_CS: u16 = 7;

fn main() {
    let mut args = std::env::args().skip(1);
    let frames: usize = args
        .next()
        .and_then(|a| a.parse().ok())
        .unwrap_or(220);
    let path = args.next().unwrap_or_else(|| "life.gif".to_string());

    let mut life = Life::new(WIDTH, HEIGHT);
    world::seed(&mut life);

    let (gw, gh) = (WIDTH * GIF_SCALE, HEIGHT * GIF_SCALE);
    let mut writer = GifWriter::create(
        Path::new(&path),
        gw as u16,
        gh as u16,
        &palette::table(),
    )
    .expect("no se pudo crear el gif");

    let mut buffer = vec![0u8; gw * gh];
    for frame in 0..frames {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let idx = life.color_index(x, y);
                for oy in 0..GIF_SCALE {
                    let row = (y * GIF_SCALE + oy) * gw + x * GIF_SCALE;
                    buffer[row..row + GIF_SCALE].fill(idx);
                }
            }
        }
        writer.frame(&buffer, DELAY_CS).expect("error al escribir el frame");
        life.step();
        if frame % 20 == 0 {
            println!("frame {frame}/{frames}  poblacion {}", life.population());
        }
    }

    writer.finish().expect("error al cerrar el gif");
    println!("Listo: {path}");
}
