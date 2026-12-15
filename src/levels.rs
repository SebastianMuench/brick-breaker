use crate::{
    BLOCKS_H, BLOCKS_W, WORLD_H, WORLD_W,
    entities::{Block, BlockCoordinates, PowerUp},
};

pub type Board = [[Block; BLOCKS_W]; BLOCKS_H];

// Each digit is the number of hits left. A zero leaves a gap.
const LAYOUTS: [[[u8; BLOCKS_W]; BLOCKS_H]; 6] = [
    [
        *b"0000000000",
        *b"0011111100",
        *b"0112222110",
        *b"1111111111",
        *b"1111001111",
        *b"0111111110",
        *b"0011111100",
        *b"0000110000",
        *b"0000000000",
        *b"0000000000",
    ],
    [
        *b"1100000011",
        *b"1210000121",
        *b"1121001211",
        *b"0112112110",
        *b"0012332100",
        *b"0112112110",
        *b"1121001211",
        *b"1210000121",
        *b"1100000011",
        *b"0000000000",
    ],
    [
        *b"2200110022",
        *b"1101221011",
        *b"1112332111",
        *b"1211111121",
        *b"1310220131",
        *b"1210330121",
        *b"1110220111",
        *b"0121111210",
        *b"0012112100",
        *b"0001111000",
    ],
    // Vault
    [
        *b"2222222222",
        *b"2122222212",
        *b"2100000012",
        *b"2102332012",
        *b"2102112012",
        *b"2102112012",
        *b"2102222012",
        *b"2100000012",
        *b"2122222212",
        *b"1111001111",
    ],
    // Twin keeps
    [
        *b"3030000303",
        *b"2320000232",
        *b"2220110222",
        *b"2021221202",
        *b"2222332222",
        *b"1312222131",
        *b"2221001222",
        *b"2022002202",
        *b"2222002222",
        *b"1111001111",
    ],
    // Crown
    [
        *b"0000330000",
        *b"3002332003",
        *b"3202332023",
        *b"2322222232",
        *b"2233333322",
        *b"1202332021",
        *b"1222222221",
        *b"0123333210",
        *b"0122222210",
        *b"0111111110",
    ],
];

pub const LEVEL_COUNT: usize = LAYOUTS.len();

// Keep the ten-slot row stride for saved target indices and projection masks.
// Portrait rounds use the first eight slots. Rotation never changes a live board.
const PORTRAIT: [[[u8; 8]; BLOCKS_H]; LEVEL_COUNT] = [
    [
        *b"00000000",
        *b"01111110",
        *b"11222211",
        *b"11111111",
        *b"11100111",
        *b"01111110",
        *b"00111100",
        *b"00011000",
        *b"00000000",
        *b"00000000",
    ],
    [
        *b"11000011",
        *b"12100121",
        *b"11211211",
        *b"01222210",
        *b"00133100",
        *b"01222210",
        *b"11211211",
        *b"12100121",
        *b"11000011",
        *b"00000000",
    ],
    [
        *b"22011022",
        *b"11122111",
        *b"11233211",
        *b"12111121",
        *b"13022031",
        *b"12033021",
        *b"11022011",
        *b"12111121",
        *b"01211210",
        *b"00111100",
    ],
    // Vault
    [
        *b"22222222",
        *b"21222212",
        *b"21000012",
        *b"21033012",
        *b"21023012",
        *b"21023012",
        *b"21022212",
        *b"21000012",
        *b"21222212",
        *b"11100111",
    ],
    // Twin keeps
    [
        *b"30300303",
        *b"23200232",
        *b"22211222",
        *b"20222202",
        *b"22233222",
        *b"13122131",
        *b"22200222",
        *b"20200202",
        *b"22200222",
        *b"11100111",
    ],
    // Crown
    [
        *b"00033000",
        *b"30233203",
        *b"32233223",
        *b"23222232",
        *b"22333322",
        *b"12033021",
        *b"12222221",
        *b"01233210",
        *b"01222210",
        *b"01111110",
    ],
];

#[derive(Clone, Copy)]
pub enum Grid {
    Standard,
    Landscape,
    Portrait,
}

impl Grid {
    pub fn mobile(self) -> bool {
        !matches!(self, Self::Standard)
    }

    pub fn brick_area_height(self) -> f32 {
        WORLD_H * if self.mobile() { 0.56 } else { 0.5 }
    }

    pub fn columns(self) -> usize {
        match self {
            Self::Standard | Self::Landscape => BLOCKS_W,
            Self::Portrait => PORTRAIT[0][0].len(),
        }
    }

    pub fn block_rect(self, column: usize, row: usize) -> BlockCoordinates {
        let width = WORLD_W / self.columns() as f32;
        let height = self.brick_area_height() / BLOCKS_H as f32;
        BlockCoordinates {
            x: column as f32 * width,
            y: row as f32 * height,
            width,
            height,
        }
    }

    pub fn new_board(self, level: usize, drop_chance: u32, items: &[PowerUp]) -> Board {
        std::array::from_fn(|row| {
            std::array::from_fn(|col| {
                let digit = match self {
                    Self::Standard | Self::Landscape => LAYOUTS[level][row][col],
                    Self::Portrait => PORTRAIT[level][row].get(col).copied().unwrap_or(b'0'),
                };
                Block::new(digit - b'0', drop_chance, items)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_require_progressively_more_hits() {
        for grid in [Grid::Standard, Grid::Portrait, Grid::Landscape] {
            let mut previous = 0;
            for level in 0..LEVEL_COUNT {
                let board = grid.new_board(level, 0, &[]);
                for row in board {
                    assert!(row[grid.columns()..].iter().all(|b| b.hits_left == 0));
                }
                let mut hits = 0;
                for block in board.iter().flatten() {
                    assert!(block.hits_left <= 3);
                    hits += usize::from(block.hits_left);
                }
                assert!(hits > previous);
                previous = hits;
            }
        }
    }
}
