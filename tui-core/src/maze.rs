#[derive(Debug, Copy, Clone)]
pub enum Tile {
    Wall,
    Air,
    Door,
}

use Tile::{Air as A, Door as D, Wall as W};

pub const WIDTH: usize = 28;
pub const HEIGHT: usize = 31;
pub const SIZE: usize = WIDTH * HEIGHT;

#[rustfmt::skip]
pub const MAZE: [Tile; SIZE] = [
 /* 0 */   W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W,
 /* 1 */   W, A, A, A, A, A, A, A, A, A, A, A, A, W, W, A, A, A, A, A, A, A, A, A, A, A, A, W,
 /* 2 */   W, A, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, A, W,
 /* 3 */   W, A, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, A, W,
 /* 4 */   W, A, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, A, W,
 /* 5 */   W, A, A, A, A, A, A, A, A, A, A, A, A, W, W, A, A, A, A, A, A, A, A, A, A, A, A, W,
 /* 6 */   W, A, W, W, W, W, A, W, W, A, W, W, A, W, W, A, W, W, A, W, W, A, W, W, W, W, A, W,
 /* 7 */   W, A, W, W, W, W, A, W, W, A, W, W, A, W, W, A, W, W, A, W, W, A, W, W, W, W, A, W,
 /* 8 */   W, A, A, A, A, A, A, W, W, A, A, A, A, W, W, A, A, A, A, W, W, A, A, A, A, A, A, W,
 /* 9 */   W, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, W, W, W, 
/* 10 */   W, W, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, W, W, 
/* 11 */   W, W, W, W, W, W, A, W, W, A, A, A, A, A, A, A, A, A, A, W, W, A, W, W, W, W, W, W, 
/* 12 */   W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, 
/* 13 */   W, W, W, W, W, W, A, W, W, A, W, A, A, A, A, A, A, W, A, W, W, A, W, W, W, W, W, W, 
/* 14 */   A, A, A, A, A, A, A, A, A, A, W, A, A, A, A, A, A, W, A, A, A, A, A, A, A, A, A, A, 
/* 15 */   W, W, W, W, W, W, A, W, W, A, W, A, A, A, A, A, A, W, A, W, W, A, W, W, W, W, W, W, 
/* 16 */   W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, 
/* 17 */   W, W, W, W, W, W, A, W, W, A, A, A, A, A, A, A, A, A, A, W, W, A, W, W, W, W, W, W,
/* 18 */   W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W,
/* 19 */   W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W,
/* 20 */   W, A, A, A, A, A, A, A, A, A, A, A, A, W, W, A, A, A, A, A, A, A, A, A, A, A, A, W,
/* 21 */   W, A, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, A, W,
/* 22 */   W, A, W, W, W, W, A, W, W, W, W, W, A, W, W, A, W, W, W, W, W, A, W, W, W, W, A, W,
/* 23 */   W, A, A, A, W, W, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, W, W, A, A, A, W,
/* 24 */   W, W, W, A, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, A, W, W, W,
/* 25 */   W, W, W, A, W, W, A, W, W, A, W, W, W, W, W, W, W, W, A, W, W, A, W, W, A, W, W, W,
/* 26 */   W, A, A, A, A, A, A, W, W, A, A, A, A, W, W, A, A, A, A, W, W, A, A, A, A, A, A, W,
/* 27 */   W, A, W, W, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, W, W, A, W,
/* 28 */   W, A, W, W, W, W, W, W, W, W, W, W, A, W, W, A, W, W, W, W, W, W, W, W, W, W, A, W,
/* 29 */   W, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, W,
/* 30 */   W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W, W,
];

pub fn with_positions() -> [(Tile, usize, usize, usize); SIZE] {
    std::array::from_fn(|i| {
        let tile = MAZE[i];
        let (x, y) = from_index(i);
        (tile, i, x, y)
    })
}

pub fn index(x: usize, y: usize) -> usize {
    y * WIDTH + x
}

pub fn from_index(i: usize) -> (usize, usize) {
    (i % WIDTH, i / WIDTH)
}

mod tests {
    use super::*;

    #[test]
    fn test_index() {
        assert_eq!(index(0, 0), 0);
        assert_eq!(index(1, 0), 1);
        assert_eq!(index(0, 1), 28);
        assert_eq!(index(5, 5), 145);
    }

    #[test]
    fn test_from_index() {
        assert_eq!(from_index(0), (0, 0));
        assert_eq!(from_index(1), (1, 0));
        assert_eq!(from_index(28), (0, 1));
        assert_eq!(from_index(145), (5, 5));
    }
}
