//! Ternary Dilithium digital signature scheme.
//!
//! Adapted from CRYSTALS-Dilithium for balanced ternary polynomial rings.
//! Uses powers of 3 for modulus (q = 3^6 or 3^7) — modular reduction is trit truncation.

// TODO: Key generation (sample A, s, compute t = A*s)
// TODO: Signing (hash-then-sign with rejection sampling)
// TODO: Verification (recompute challenge, check bounds)
// TODO: Parameter sets: Fast (n=256, q=729) and Strong (n=512, q=2187)
