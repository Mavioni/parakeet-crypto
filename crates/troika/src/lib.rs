//! # troika
//!
//! Troika sponge hash function — ternary-native cryptographic hashing.
//!
//! Provides Troika-243 (≈385-bit security) and Troika-384 (≈609-bit security)
//! hash functions operating on balanced ternary, built on the `TernaryBackend` trait.

pub mod sbox;
pub mod permutation;
pub mod sponge;

// Public API — will be implemented in sub-project 2
// pub fn troika_243(input: &[u8]) -> TritVec { ... }
// pub fn troika_384(input: &[u8]) -> TritVec { ... }
// pub struct TroikaHasher { ... }
