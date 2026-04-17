use crate::tritvec::TritVec;
use crate::trit::Trit;

/// S-box definition: maps 3 input trits to 3 output trits.
/// Stored as a 27-entry lookup table (3^3 = 27 possible inputs).
pub struct SBox {
    /// table[i] = output for input i, where i is the 3-trit input
    /// interpreted as a balanced ternary number mapped to 0..26.
    pub table: [u8; 27],
}

/// Hardware abstraction for bulk ternary operations.
///
/// All crypto primitives (Troika, NTRU, Dilithium) are implemented against
/// this trait. Backends provide optimized implementations for different hardware.
pub trait TernaryBackend: Send + Sync {
    /// Create a state from a slice of trits.
    fn from_trits(trits: &[Trit]) -> TritVec;

    /// Extract trits from a TritVec.
    fn to_trits(state: &TritVec) -> Vec<Trit>;

    /// Number of trits in the state.
    fn state_len(state: &TritVec) -> usize;

    /// Element-wise balanced ternary addition.
    fn add(a: &TritVec, b: &TritVec) -> TritVec;

    /// Element-wise balanced ternary multiplication.
    fn mul(a: &TritVec, b: &TritVec) -> TritVec;

    /// Negate all trits.
    fn neg(state: &TritVec) -> TritVec;

    /// Circular shift left by `n` trit positions.
    fn shift_left(state: &TritVec, n: usize) -> TritVec;

    /// Circular shift right by `n` trit positions.
    fn shift_right(state: &TritVec, n: usize) -> TritVec;

    /// Apply a 3-trit S-box to each consecutive 3-trit block.
    fn apply_sbox(state: &mut TritVec, sbox: &SBox);

    /// Polynomial multiplication in Z_3[x] / (x^n + 1).
    /// Both inputs must have exactly `n` trit-coefficients.
    fn poly_mul_ring(a: &TritVec, b: &TritVec, n: usize) -> TritVec;

    /// Polynomial addition in Z_3[x] / (x^n + 1).
    fn poly_add_ring(a: &TritVec, b: &TritVec, n: usize) -> TritVec;

    /// Check if all trits are zero.
    fn is_zero(state: &TritVec) -> bool;
}
