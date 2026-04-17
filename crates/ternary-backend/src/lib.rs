//! # ternary-backend
//!
//! Hardware-abstracted ternary computation primitives.
//!
//! Provides the `TernaryBackend` trait and two implementations:
//! - **Portable**: Pure Rust, works everywhere
//! - **SIMD**: AVX2/NEON accelerated (feature-gated)
//!
//! All crypto operations in parakeet-crypto are built against this trait,
//! allowing transparent backend switching at runtime.

pub mod trit;
pub mod tritvec;
pub mod backend;
pub mod portable;
pub mod pack;

#[cfg(feature = "simd")]
pub mod simd;

pub use trit::Trit;
pub use tritvec::TritVec;
pub use backend::TernaryBackend;
pub use portable::PortableBackend;
pub use pack::{tritpack_encode, tritpack_decode};

/// Returns the fastest available backend for the current platform.
pub fn auto_backend() -> PortableBackend {
    // TODO: runtime SIMD detection when simd feature is enabled
    PortableBackend::new()
}
