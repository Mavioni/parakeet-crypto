use crate::backend::{SBox, TernaryBackend};
use crate::trit::Trit;
use crate::tritvec::TritVec;

/// Pure Rust portable backend. Reference implementation.
///
/// All operations loop over individual trits. Correct but not fast.
/// The SIMD backend must produce identical output for all inputs.
pub struct PortableBackend;

impl PortableBackend {
    pub fn new() -> Self {
        PortableBackend
    }
}

impl Default for PortableBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl TernaryBackend for PortableBackend {
    fn from_trits(trits: &[Trit]) -> TritVec {
        TritVec::from_trits(trits)
    }

    fn to_trits(state: &TritVec) -> Vec<Trit> {
        state.to_trits()
    }

    fn state_len(state: &TritVec) -> usize {
        state.len()
    }

    fn add(a: &TritVec, b: &TritVec) -> TritVec {
        assert_eq!(a.len(), b.len(), "add: length mismatch");
        let trits: Vec<Trit> = (0..a.len())
            .map(|i| a.get(i) + b.get(i))
            .collect();
        TritVec::from_trits(&trits)
    }

    fn mul(a: &TritVec, b: &TritVec) -> TritVec {
        assert_eq!(a.len(), b.len(), "mul: length mismatch");
        let trits: Vec<Trit> = (0..a.len())
            .map(|i| a.get(i) * b.get(i))
            .collect();
        TritVec::from_trits(&trits)
    }

    fn neg(state: &TritVec) -> TritVec {
        let trits: Vec<Trit> = (0..state.len())
            .map(|i| -state.get(i))
            .collect();
        TritVec::from_trits(&trits)
    }

    fn shift_left(state: &TritVec, n: usize) -> TritVec {
        let len = state.len();
        if len == 0 {
            return TritVec::new();
        }
        let n = n % len;
        let trits: Vec<Trit> = (0..len)
            .map(|i| state.get((i + n) % len))
            .collect();
        TritVec::from_trits(&trits)
    }

    fn shift_right(state: &TritVec, n: usize) -> TritVec {
        let len = state.len();
        if len == 0 {
            return TritVec::new();
        }
        let n = n % len;
        let trits: Vec<Trit> = (0..len)
            .map(|i| state.get((i + len - n) % len))
            .collect();
        TritVec::from_trits(&trits)
    }

    fn apply_sbox(state: &mut TritVec, sbox: &SBox) {
        let len = state.len();
        assert!(len % 3 == 0, "apply_sbox: length must be divisible by 3");

        for i in (0..len).step_by(3) {
            // Read 3 trits, convert to lookup index (0..26)
            let t0 = state.get(i).to_i8() + 1;     // 0, 1, 2
            let t1 = state.get(i + 1).to_i8() + 1;
            let t2 = state.get(i + 2).to_i8() + 1;
            let index = (t0 as usize) * 9 + (t1 as usize) * 3 + (t2 as usize);

            // Look up output
            let out = sbox.table[index];
            let o0 = Trit::from_i8((out / 9) as i8 - 1);
            let o1 = Trit::from_i8(((out % 9) / 3) as i8 - 1);
            let o2 = Trit::from_i8((out % 3) as i8 - 1);

            state.set(i, o0);
            state.set(i + 1, o1);
            state.set(i + 2, o2);
        }
    }

    fn poly_mul_ring(a: &TritVec, b: &TritVec, n: usize) -> TritVec {
        assert_eq!(a.len(), n, "poly_mul_ring: a length mismatch");
        assert_eq!(b.len(), n, "poly_mul_ring: b length mismatch");

        // Schoolbook multiplication in Z_3[x] / (x^n + 1)
        // Result coefficient c_k = sum_{i+j=k} a_i*b_j - sum_{i+j=k+n} a_i*b_j
        let mut result = vec![0i8; n];
        for i in 0..n {
            let ai = a.get(i).to_i8();
            if ai == 0 {
                continue;
            }
            for j in 0..n {
                let bj = b.get(j).to_i8();
                if bj == 0 {
                    continue;
                }
                let k = i + j;
                if k < n {
                    result[k] += ai * bj;
                } else {
                    // x^n = -1 in the ring, so x^{n+r} = -x^r
                    result[k - n] -= ai * bj;
                }
            }
        }

        // Reduce mod 3 (balanced: map to {-1, 0, 1})
        let trits: Vec<Trit> = result
            .iter()
            .map(|&v| {
                let r = ((v % 3) + 3) % 3; // non-negative remainder
                Trit::from_i8(if r == 2 { -1 } else { r as i8 })
            })
            .collect();
        TritVec::from_trits(&trits)
    }

    fn poly_add_ring(a: &TritVec, b: &TritVec, n: usize) -> TritVec {
        assert_eq!(a.len(), n, "poly_add_ring: a length mismatch");
        assert_eq!(b.len(), n, "poly_add_ring: b length mismatch");

        let trits: Vec<Trit> = (0..n)
            .map(|i| {
                let sum = a.get(i).to_i8() as i16 + b.get(i).to_i8() as i16;
                let r = ((sum % 3) + 3) % 3;
                Trit::from_i8(if r == 2 { -1 } else { r as i8 })
            })
            .collect();
        TritVec::from_trits(&trits)
    }

    fn is_zero(state: &TritVec) -> bool {
        state.words().iter().all(|&w| w == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let a = TritVec::from_trits(&[Trit::Pos, Trit::Neg, Trit::Zero]);
        let b = TritVec::from_trits(&[Trit::Neg, Trit::Neg, Trit::Pos]);
        let c = PortableBackend::add(&a, &b);
        assert_eq!(c.get(0), Trit::Zero);   // +1 + -1 = 0
        assert_eq!(c.get(1), Trit::Neg);    // -1 + -1 = clamped -1
        assert_eq!(c.get(2), Trit::Pos);    // 0 + 1 = 1
    }

    #[test]
    fn test_neg() {
        let a = TritVec::from_trits(&[Trit::Pos, Trit::Neg, Trit::Zero]);
        let b = PortableBackend::neg(&a);
        assert_eq!(b.get(0), Trit::Neg);
        assert_eq!(b.get(1), Trit::Pos);
        assert_eq!(b.get(2), Trit::Zero);
    }

    #[test]
    fn test_shift_left() {
        let a = TritVec::from_trits(&[Trit::Pos, Trit::Neg, Trit::Zero]);
        let b = PortableBackend::shift_left(&a, 1);
        // Shift left by 1: [Neg, Zero, Pos]
        assert_eq!(b.get(0), Trit::Neg);
        assert_eq!(b.get(1), Trit::Zero);
        assert_eq!(b.get(2), Trit::Pos);
    }

    #[test]
    fn test_poly_add_ring() {
        let a = TritVec::from_trits(&[Trit::Pos, Trit::Pos, Trit::Neg]);
        let b = TritVec::from_trits(&[Trit::Pos, Trit::Neg, Trit::Pos]);
        let c = PortableBackend::poly_add_ring(&a, &b, 3);
        // (1 + 1) mod 3 balanced = -1, (1 + -1) = 0, (-1 + 1) = 0
        assert_eq!(c.get(0), Trit::Neg);
        assert_eq!(c.get(1), Trit::Zero);
        assert_eq!(c.get(2), Trit::Zero);
    }

    #[test]
    fn test_is_zero() {
        assert!(PortableBackend::is_zero(&TritVec::zeros(100)));
        let mut tv = TritVec::zeros(10);
        tv.set(5, Trit::Pos);
        assert!(!PortableBackend::is_zero(&tv));
    }
}
