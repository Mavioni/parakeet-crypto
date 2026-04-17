//! Ternary polynomial sampling for lattice crypto.
//!
//! Provides rejection sampling of balanced ternary polynomials
//! using cryptographically secure randomness.

// TODO: Sample uniform ternary polynomial (each coefficient i.i.d. from {-1, 0, +1})
// TODO: Sample sparse ternary polynomial (fixed Hamming weight)
// TODO: Sample from centered binomial distribution (for Dilithium noise)
// TODO: All sampling must use OsRng (CSPRNG)
