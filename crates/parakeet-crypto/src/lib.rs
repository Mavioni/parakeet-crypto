//! # parakeet-crypto
//!
//! Ternary-native cryptographic primitives for the post-quantum era.
//!
//! This is the facade crate — it re-exports everything from the individual crates
//! so consumers can depend on a single package.
//!
//! ## Crates
//!
//! - `ternary-backend` — TernaryBackend trait, Trit, TritVec, portable + SIMD backends
//! - `troika` — Troika sponge hash function (243/384-trit output)
//! - `lattice` — NTRU KEM + ternary Dilithium signatures

pub use ternary_backend as backend;
pub use ternary_backend::{Trit, TritVec, TernaryBackend, PortableBackend};
pub use ternary_backend::{tritpack_encode, tritpack_decode};
pub use ternary_backend::auto_backend;

/// Prelude — import everything you need with `use parakeet_crypto::prelude::*`
pub mod prelude {
    pub use crate::{Trit, TritVec, TernaryBackend, PortableBackend};
    pub use crate::{tritpack_encode, tritpack_decode};
    pub use crate::auto_backend;
}
