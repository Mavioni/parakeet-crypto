//! Parameter sets for lattice cryptographic schemes.

/// NTRU parameter set.
pub struct NtruParams {
    /// Ring dimension (polynomial degree)
    pub n: usize,
    /// Large modulus for coefficient arithmetic
    pub q: u32,
    /// Security level description
    pub security: &'static str,
}

/// Pre-defined NTRU parameter sets.
pub mod ntru {
    use super::NtruParams;

    /// Fast parameters: ~128-bit security, smaller keys
    pub const FAST: NtruParams = NtruParams {
        n: 509,
        q: 2048,
        security: "128-bit",
    };

    /// Strong parameters: ~192-bit security, larger keys
    pub const STRONG: NtruParams = NtruParams {
        n: 677,
        q: 2048,
        security: "192-bit",
    };
}

/// Ternary Dilithium parameter set.
pub struct DilithiumParams {
    /// Ring dimension
    pub n: usize,
    /// Modulus (power of 3 for ternary-native reduction)
    pub q: u32,
    /// Number of matrix rows
    pub k: usize,
    /// Number of matrix columns
    pub l: usize,
    /// Security level description
    pub security: &'static str,
}

/// Pre-defined Dilithium parameter sets.
pub mod dilithium {
    use super::DilithiumParams;

    /// Fast parameters: ~128-bit security, q = 3^6 = 729
    pub const FAST: DilithiumParams = DilithiumParams {
        n: 256,
        q: 729,    // 3^6 — modular reduction = trit truncation
        k: 4,
        l: 4,
        security: "128-bit",
    };

    /// Strong parameters: ~192-bit security, q = 3^7 = 2187
    pub const STRONG: DilithiumParams = DilithiumParams {
        n: 512,
        q: 2187,   // 3^7
        k: 6,
        l: 5,
        security: "192-bit",
    };
}
