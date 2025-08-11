use enum_assoc::Assoc;

pub struct Space;

pub type Vector = euclid::Vector2D<i32, Space>;

#[derive(Assoc, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[func(pub const fn vector(self) -> Vector)]
pub enum Direction {
    #[assoc(vector = Vector::new(-1, 0))]
    Up,
    #[assoc(vector = Vector::new(0, 1))]
    Right,
    #[assoc(vector = Vector::new(1, 0))]
    Down,
    #[assoc(vector = Vector::new(0, -1))]
    Left,
}
