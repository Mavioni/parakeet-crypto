//! # lattice
//!
//! Ternary lattice-based post-quantum cryptography.
//!
//! - **NTRU KEM**: Key encapsulation in Z₃[x]/(xⁿ+1) with ternary polynomial coefficients
//! - **Ternary Dilithium**: Digital signatures adapted for balanced ternary rings
//!
//! Both schemes use Troika for internal hashing and `TernaryBackend` for
//! polynomial arithmetic.

pub mod ntru;
pub mod dilithium;
pub mod params;
pub mod sampling;

// Public API — will be implemented in sub-project 3
// pub fn ntru_keygen(params: &NtruParams) -> (NtruSecretKey, NtruPublicKey) { ... }
// pub fn dilithium_keygen(params: &DilithiumParams) -> (SigningKey, VerifyKey) { ... }
