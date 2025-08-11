use crate::{
    maze,
    space::{Direction, Vector},
};

#[derive(Debug)]
pub struct Pacman {
    pub(crate) position: Vector,
    pub(crate) direction: Direction,
}

impl Pacman {
    pub(crate) fn new() -> Self {
        Self {
            position: Vector::new(1, 1),
            direction: Direction::Left,
        }
    }
}
