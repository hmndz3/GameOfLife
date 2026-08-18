//! Catalogo de organismos. Cada patron se escribe como arte ASCII:
//! `O` es celula viva, cualquier otro caracter es celula muerta.

pub struct Pattern {
    pub name: &'static str,
    pub rows: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Orient {
    R0,
    R90,
    R180,
    R270,
    /// Espejo horizontal, luego la rotacion indicada.
    M0,
    M90,
    M180,
    M270,
}

impl Pattern {
    pub fn width(&self) -> usize {
        self.rows.iter().map(|r| r.len()).max().unwrap_or(0)
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Coordenadas vivas ya transformadas, relativas a la esquina superior
    /// izquierda del patron orientado.
    pub fn cells(&self, orient: Orient) -> Vec<(usize, usize)> {
        let (w, h) = (self.width(), self.height());
        let mut out = Vec::new();
        for (y, row) in self.rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch != 'O' {
                    continue;
                }
                let (mut x, y) = (x, y);
                if matches!(orient, Orient::M0 | Orient::M90 | Orient::M180 | Orient::M270) {
                    x = w - 1 - x;
                }
                out.push(match orient {
                    Orient::R0 | Orient::M0 => (x, y),
                    Orient::R90 | Orient::M90 => (h - 1 - y, x),
                    Orient::R180 | Orient::M180 => (w - 1 - x, h - 1 - y),
                    Orient::R270 | Orient::M270 => (y, w - 1 - x),
                });
            }
        }
        out
    }
}

macro_rules! pattern {
    ($id:ident, $name:literal, [$($row:literal),+ $(,)?]) => {
        pub const $id: Pattern = Pattern { name: $name, rows: &[$($row),+] };
    };
}

// --- Still lifes ---

pattern!(BLOCK, "block", ["OO", "OO"]);
pattern!(BEEHIVE, "beehive", [".OO.", "O..O", ".OO."]);
pattern!(LOAF, "loaf", [".OO.", "O..O", ".O.O", "..O."]);
pattern!(BOAT, "boat", ["OO.", "O.O", ".O."]);
pattern!(TUB, "tub", [".O.", "O.O", ".O."]);
pattern!(SHIP, "ship", ["OO.", "O.O", ".OO"]);
pattern!(POND, "pond", [".OO.", "O..O", "O..O", ".OO."]);

// --- Osciladores ---

pattern!(BLINKER, "blinker", ["OOO"]);
pattern!(TOAD, "toad", [".OOO", "OOO."]);
pattern!(BEACON, "beacon", ["OO..", "OO..", "..OO", "..OO"]);
pattern!(
    PULSAR,
    "pulsar",
    [
        "..OOO...OOO..",
        ".............",
        "O....O.O....O",
        "O....O.O....O",
        "O....O.O....O",
        "..OOO...OOO..",
        ".............",
        "..OOO...OOO..",
        "O....O.O....O",
        "O....O.O....O",
        "O....O.O....O",
        ".............",
        "..OOO...OOO..",
    ]
);
pattern!(
    PENTADECATHLON,
    "pentadecathlon",
    ["..O....O..", "OO.OOOO.OO", "..O....O.."]
);

// --- Naves ---

pattern!(GLIDER, "glider", [".O.", "..O", "OOO"]);
pattern!(
    LWSS,
    "lightweight spaceship",
    [".O..O", "O....", "O...O", "OOOO."]
);
pattern!(
    MWSS,
    "middleweight spaceship",
    ["...O..", ".O...O", "O.....", "O....O", "OOOOO."]
);
pattern!(
    HWSS,
    "heavyweight spaceship",
    ["...OO..", ".O....O", "O......", "O.....O", "OOOOOO."]
);

// --- Generadores y matusalenes ---

pattern!(
    GOSPER_GUN,
    "gosper glider gun",
    [
        "........................O...........",
        "......................O.O...........",
        "............OO......OO............OO",
        "...........O...O....OO............OO",
        "OO........O.....O...OO..............",
        "OO........O...O.OO....O.O...........",
        "..........O.....O.......O...........",
        "...........O...O....................",
        "............OO......................",
    ]
);
pattern!(ACORN, "acorn", [".O.....", "...O...", "OO..OOO"]);
pattern!(DIEHARD, "diehard", ["......O.", "OO......", ".O...OOO"]);
pattern!(R_PENTOMINO, "r-pentomino", [".OO", "OO.", ".O."]);
