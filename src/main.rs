use minifb::{Key, KeyRepeat, Window, WindowOptions};

use game_of_life::framebuffer::Framebuffer;
use game_of_life::life::Life;
use game_of_life::palette;
use game_of_life::world::{self, HEIGHT, SCALE, WIDTH};

const FPS: usize = 15;

fn main() {
    let colors = palette::table();
    let mut fb = Framebuffer::new(WIDTH, HEIGHT, palette::BACKGROUND_RGB);
    let mut life = Life::new(WIDTH, HEIGHT);
    world::seed(&mut life);

    let mut window = Window::new(
        "Conway's Game of Life - [Espacio] pausa  [N] paso  [R] reinicia  [Esc] salir",
        WIDTH * SCALE,
        HEIGHT * SCALE,
        WindowOptions::default(),
    )
    .expect("no se pudo abrir la ventana");
    window.set_target_fps(FPS);

    let mut screen = vec![0u32; WIDTH * SCALE * HEIGHT * SCALE];
    let mut paused = false;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            paused = !paused;
        }
        if window.is_key_pressed(Key::R, KeyRepeat::No) {
            life.reset();
            world::seed(&mut life);
        }
        if !paused || window.is_key_pressed(Key::N, KeyRepeat::No) {
            life.step();
        }

        render(&mut fb, &life, &colors);
        fb.blit_scaled(&mut screen, SCALE);
        window
            .update_with_buffer(&screen, WIDTH * SCALE, HEIGHT * SCALE)
            .expect("no se pudo actualizar la ventana");
    }
}

/// El framebuffer no se limpia: cada celda se repinta con el color que le
/// toca segun su estado, y eso ya borra el frame anterior. `get_color`
/// evita reescribir las celdas cuyo color no cambio.
fn render(fb: &mut Framebuffer, life: &Life, colors: &[u32]) {
    for y in 0..fb.height {
        for x in 0..fb.width {
            let color = colors[life.color_index(x, y) as usize];
            if fb.get_color(x, y) != color {
                fb.set_current_color(color);
                fb.point(x, y);
            }
        }
    }
}
