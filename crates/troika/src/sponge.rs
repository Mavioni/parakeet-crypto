//! Sponge construction for Troika hashing.
//!
//! Absorbs input data in rate-sized blocks, applies the Troika permutation,
//! and squeezes output of the desired length.

// TODO: Implement absorb/squeeze phases
// TODO: Byte-to-trit conversion (1 byte → 6 trits)
// TODO: Padding (append Pos trit, then Zeros to fill rate)
