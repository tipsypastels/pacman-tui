use crate::{Changeset, ghost::Ghosts, pacman::Pacman};

pub struct State {
    pub(crate) pacman: Pacman,
    pub(crate) ghosts: Ghosts,
}

impl State {
    pub fn new() -> Self {
        Self {
            pacman: Pacman::new(),
            ghosts: Ghosts::new(),
        }
    }

    pub fn tick(&mut self, changeset: &mut Changeset) {}
}
