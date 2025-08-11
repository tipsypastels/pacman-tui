mod changeset;
mod ghost;
mod level;
mod maze;
mod pacman;
mod space;
mod state;
mod tick;

pub use self::{
    changeset::Changeset,
    ghost::{Ghost, GhostId, Ghosts},
    level::Contents,
    maze::{HEIGHT as MAZE_HEIGHT, SIZE as MAZE_SIZE, WIDTH as MAZE_WIDTH},
    tick::FPS,
};

use self::state::State;

pub struct Core {
    state: State,
    changeset: Changeset,
}

impl Core {
    pub fn new() -> Self {
        Self {
            state: State::new(),
            changeset: Changeset::default(),
        }
    }

    pub fn contents(&self) -> [Contents; MAZE_SIZE] {
        Contents::new(&self.state)
    }

    #[must_use]
    pub fn tick(&mut self) -> Changeset {
        self.state.tick(&mut self.changeset);
        std::mem::take(&mut self.changeset)
    }
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
