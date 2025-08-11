use crate::{ghost::GhostId, maze, space::Vector, state::State};

#[derive(Debug, Copy, Clone)]
pub enum Contents {
    Empty,
    Wall,
    Pacman,
    Ghost(GhostId),
}

impl Contents {
    pub(crate) fn new(state: &State) -> [Self; crate::maze::SIZE] {
        maze::with_positions().map(|(tile, _i, x, y)| {
            let position = Vector::new(x as i32, y as i32);
            match () {
                () if state.pacman.position == position => Self::Pacman,
                () if state.ghosts.blinky.position == position => Self::Ghost(GhostId::Blinky),
                () if state.ghosts.pinky.position == position => Self::Ghost(GhostId::Pinky),
                () if state.ghosts.inky.position == position => Self::Ghost(GhostId::Inky),
                () if state.ghosts.clyde.position == position => Self::Ghost(GhostId::Clyde),
                () if matches!(tile, maze::Tile::Wall) => Self::Wall,
                () => Self::Empty,
            }
        })
    }
}
