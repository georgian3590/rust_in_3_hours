//! # traits3 — Operator overloading & `From`/`TryFrom`
//!
//! Implement `std::ops` traits for a 2D vector `Vec2`:
//! - `Add`, `Sub`, `Neg`, `AddAssign`, and `Mul<f64>` (so `v * 2.0` works)
//! - `From<(f64, f64)> for Vec2` (which also unlocks `.into()`)
//! - `TryFrom<&[f64]> for Vec2` (succeeds iff slice length is 2)

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        todo!()
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        todo!()
    }
}

impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self {
        todo!()
    }
}

impl Mul<f64> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        todo!()
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        todo!()
    }
}

impl From<(f64, f64)> for Vec2 {
    fn from(pair: (f64, f64)) -> Self {
        todo!()
    }
}

impl TryFrom<&[f64]> for Vec2 {
    type Error = &'static str;
    fn try_from(slice: &[f64]) -> Result<Self, Self::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_ops() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, -4.0);
        assert_eq!(a + b, Vec2::new(4.0, -2.0));
        assert_eq!(a - b, Vec2::new(-2.0, 6.0));
        assert_eq!(-a, Vec2::new(-1.0, -2.0));
        assert_eq!(a * 2.5, Vec2::new(2.5, 5.0));

        let mut c = a;
        c += b;
        assert_eq!(c, Vec2::new(4.0, -2.0));
    }

    #[test]
    fn from_tuple_and_into() {
        let v1 = Vec2::from((5.0, 6.0));
        let v2: Vec2 = (5.0, 6.0).into();
        assert_eq!(v1, Vec2::new(5.0, 6.0));
        assert_eq!(v1, v2);
    }

    #[test]
    fn try_from_slice() {
        assert_eq!(Vec2::try_from([1.5, -2.5].as_slice()), Ok(Vec2::new(1.5, -2.5)));
        assert!(Vec2::try_from([1.0].as_slice()).is_err());
        assert!(Vec2::try_from([1.0, 2.0, 3.0].as_slice()).is_err());
        assert!(Vec2::try_from([].as_slice()).is_err());
    }
}
