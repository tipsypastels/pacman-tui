use crate::{
    pacman::Pacman,
    space::{Direction, Vector},
};
use enum_assoc::Assoc;
use enum_fun::Name;

#[derive(Debug)]
pub struct Ghosts {
    pub(crate) blinky: GhostData,
    pub(crate) pinky: GhostData,
    pub(crate) inky: GhostData,
    pub(crate) clyde: GhostData,
}

impl Ghosts {
    pub(crate) fn new() -> Self {
        Self {
            blinky: GhostData::new(1),
            pinky: GhostData::new(2),
            inky: GhostData::new(3),
            clyde: GhostData::new(4),
        }
    }
}

#[derive(Debug)]
pub struct Ghost {
    id: GhostId,
    data: GhostData,
}

#[derive(Assoc, Name, Debug, Copy, Clone)]
// #[func(const fn chase_target_fn(self) -> chase_target::Fn)]
#[name(base = "title case")]
pub enum GhostId {
    // #[assoc(chase_target_fn = chase_target::blinky)]
    Blinky,
    // #[assoc(chase_target_fn = chase_target::pinky)]
    Pinky,
    // #[assoc(chase_target_fn = chase_target::inky)]
    Inky,
    // #[assoc(chase_target_fn = chase_target::clyde)]
    Clyde,
}

#[derive(Debug)]
pub(crate) struct GhostData {
    pub(crate) position: Vector,
    pub(crate) direction: Direction,
}

impl GhostData {
    fn new(i: i32) -> Self {
        Self {
            position: Vector::new(i, i),
            direction: Direction::Right,
        }
    }
}

// mod chase_target {
//     use super::*;

//     pub type Fn = fn(&Pacman, &Ghosts) -> Vector;

//     pub fn blinky(pacman: &Pacman, _ghosts: &Ghosts) -> Vector {
//         pacman.position
//     }

//     pub fn pinky(pacman: &Pacman, _ghosts: &Ghosts) -> Vector {
//         const TILES_IN_FRONT: i32 = 4;

//         pacman.position + pacman.direction.vector() * TILES_IN_FRONT
//     }

//     pub fn inky(pacman: &Pacman, ghosts: &Ghosts) -> Vector {
//         const INTERMEDIATE_TILES_IN_FRONT: i32 = 2;

//         // let intermediate =
//         //     pacman.position + pacman.direction.vector() * INTERMEDIATE_TILES_IN_FRONT;
//         // let blinky_to_intermediate;

//         todo!()
//     }

//     pub fn clyde(pacman: &Pacman, ghosts: &Ghosts) -> Vector {
//         todo!()
//     }
// }
