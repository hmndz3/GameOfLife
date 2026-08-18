# Conway's Game of Life — "Mandala de Gliders"

Renderizado en tiempo real sobre un framebuffer propio. Toda la escritura de
píxeles pasa por una única función `point`.

![Game of Life](life.gif)

## Cómo correrlo

```bash
cargo run --release
```

| Tecla | Acción |
|-------|--------|
| `Espacio` | pausa / reanuda |
| `N` | avanza un turno (con el juego pausado) |
| `R` | reinicia el patrón |
| `Esc` | salir |

Para regenerar el GIF de la animación:

```bash
cargo run --release --bin gif -- 240 life.gif
```

## Cómo está hecho

**Framebuffer más pequeño que la ventana.** El juego corre a 160×100 y se
escala ×6 al presentarlo, así que la ventana es de 960×600 pero cada célula
es un píxel real de la simulación. El framebuffer nunca se limpia: cada turno
repinta todas las celdas, y `get_color` evita reescribir las que no
cambiaron.

**Bordes toroidales.** Los vecinos se calculan con módulo, así que lo que sale
por un borde regresa por el opuesto. Las naves nunca se pierden y los patrones
se cruzan entre sí.

**Color por edad.** Una célula recién nacida se pinta blanco-cian y se va
enfriando hacia azul, violeta y dorado según los turnos que lleve viva (curva
de raíz cuadrada, para que el color cambie desde los primeros turnos). Las que
mueren dejan un rastro violeta que se apaga en 12 frames. El efecto visual:
las estructuras estables brillan doradas y el caos activo brilla cian.

**GIF sin dependencias.** El encoder GIF89a con compresión LZW está escrito a
mano con la librería estándar. La única dependencia del proyecto es `minifb`
para abrir la ventana.

## El patrón inicial

Anillos concéntricos alrededor de un pulsar central:

| Anillo | Contenido |
|--------|-----------|
| Núcleo | Pulsar + 4 pentadecathlons en cruz |
| 1 | 8 osciladores cortos (beacon, toad, blinker) |
| 2 | 4 pulsares en las diagonales + still lifes entre ellos |
| 3 | 8 gliders apuntando al centro, alternados con still lifes |
| Esquinas | 4 cañones de Gosper girados para converger en el centro |
| Bordes | Convoy de LWSS / MWSS / HWSS |
| Semillas | Acorn, R-pentomino y dos diehards |

Los cañones disparan hacia adentro, la mandala se rompe de forma simétrica y
el tablero termina lleno de un caos que se auto-alimenta.

## Organismos implementados

**Still lifes:** block, beehive, loaf, boat, tub, ship, pond
**Osciladores:** blinker, toad, beacon, pulsar (p3), pentadecathlon (p15)
**Naves:** glider, LWSS, MWSS, HWSS
**Generadores y matusalenes:** cañón de Gosper, acorn, diehard, R-pentomino

Cada organismo se declara como arte ASCII y se puede rotar o reflejar:

```rust
pattern!(GLIDER, "glider", [".O.", "..O", "OOO"]);

life.spawn(&GLIDER, 20, 30, Orient::R90);
```

## Tests

```bash
cargo test
```

Verifican que los patrones del catálogo son correctos: las naves se trasladan
sin deformarse, los still lifes no cambian, cada oscilador vuelve a su estado
en su período y el cañón de Gosper crece indefinidamente.

## Estructura

```
src/
  main.rs         ventana minifb y loop de render
  lib.rs
  world.rs        composición del patrón inicial
  life.rs         reglas de Conway, wrap toroidal, edad y rastro
  organisms.rs    catálogo de patrones + rotaciones
  framebuffer.rs  point, get_color y escalado a la ventana
  palette.rs      paleta indexada compartida por pantalla y GIF
  gif.rs          encoder GIF89a con LZW
  bin/gif.rs      genera life.gif desde la misma simulación
```
