use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Neg};
use zeroize::Zeroize;

/// A balanced ternary digit: Neg (-1), Zero (0), or Pos (+1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Zeroize)]
#[repr(u8)]
pub enum Trit {
    Neg = 0b10,
    Zero = 0b00,
    Pos = 0b01,
}

impl Trit {
    /// Convert to i8 value.
    pub fn to_i8(self) -> i8 {
        match self {
            Trit::Pos => 1,
            Trit::Zero => 0,
            Trit::Neg => -1,
        }
    }

    /// Convert from i8 (clamped to {-1, 0, 1}).
    pub fn from_i8(v: i8) -> Self {
        match v {
            1.. => Trit::Pos,
            0 => Trit::Zero,
            _ => Trit::Neg,
        }
    }

    /// Convert from packed 2-bit representation.
    pub fn from_packed(bits: u8) -> Self {
        match bits & 0b11 {
            0b01 => Trit::Pos,
            0b10 => Trit::Neg,
            _ => Trit::Zero,
        }
    }

    /// Convert to packed 2-bit representation.
    pub fn to_packed(self) -> u8 {
        self as u8
    }
}

impl Add for Trit {
    type Output = Trit;
    fn add(self, rhs: Trit) -> Trit {
        Trit::from_i8((self.to_i8() + rhs.to_i8()).clamp(-1, 1))
    }
}

impl Mul for Trit {
    type Output = Trit;
    fn mul(self, rhs: Trit) -> Trit {
        Trit::from_i8(self.to_i8() * rhs.to_i8())
    }
}

impl Neg for Trit {
    type Output = Trit;
    fn neg(self) -> Trit {
        match self {
            Trit::Pos => Trit::Neg,
            Trit::Neg => Trit::Pos,
            Trit::Zero => Trit::Zero,
        }
    }
}

impl std::fmt::Display for Trit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trit::Pos => write!(f, "+"),
            Trit::Zero => write!(f, "0"),
            Trit::Neg => write!(f, "-"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_all() {
        assert_eq!(Trit::Pos + Trit::Pos, Trit::Pos);
        assert_eq!(Trit::Pos + Trit::Zero, Trit::Pos);
        assert_eq!(Trit::Pos + Trit::Neg, Trit::Zero);
        assert_eq!(Trit::Zero + Trit::Zero, Trit::Zero);
        assert_eq!(Trit::Zero + Trit::Neg, Trit::Neg);
        assert_eq!(Trit::Neg + Trit::Neg, Trit::Neg);
    }

    #[test]
    fn test_mul_all() {
        assert_eq!(Trit::Pos * Trit::Pos, Trit::Pos);
        assert_eq!(Trit::Pos * Trit::Neg, Trit::Neg);
        assert_eq!(Trit::Neg * Trit::Neg, Trit::Pos);
        assert_eq!(Trit::Zero * Trit::Pos, Trit::Zero);
    }

    #[test]
    fn test_neg() {
        assert_eq!(-Trit::Pos, Trit::Neg);
        assert_eq!(-Trit::Neg, Trit::Pos);
        assert_eq!(-Trit::Zero, Trit::Zero);
    }

    #[test]
    fn test_packed_roundtrip() {
        for trit in [Trit::Neg, Trit::Zero, Trit::Pos] {
            assert_eq!(Trit::from_packed(trit.to_packed()), trit);
        }
    }
}
