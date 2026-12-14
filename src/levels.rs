use crate::{
    BLOCKS_H, BLOCKS_W,
    entities::{Block, PowerUp},
};

pub type Board = [[Block; BLOCKS_W]; BLOCKS_H];

// Each digit is the number of hits left. A zero leaves a gap.
const LAYOUTS: [[[u8; BLOCKS_W]; BLOCKS_H]; 3] = [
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
];

pub const LEVEL_COUNT: usize = LAYOUTS.len();

pub fn new_board(level: usize, drop_chance: u32, items: &[PowerUp]) -> Board {
    LAYOUTS[level].map(|row| row.map(|digit| Block::new(digit - b'0', drop_chance, items)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_require_progressively_more_hits() {
        let mut previous = 0;
        for level in 0..LEVEL_COUNT {
            let board = new_board(level, 0, &[]);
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
