# Architecture — parakeet-crypto

## Crate Dependency Graph

```
┌─────────────────────────────────────────────────────────┐
│                    parakeet-crypto                       │
│                    (facade crate)                        │
│                                                         │
│   pub use troika::*;                                    │
│   pub use lattice::*;                                   │
│   pub use ternary_backend::*;                           │
└──────────┬──────────────────┬──────────────────┬────────┘
           │                  │                  │
     ┌─────▼─────┐    ┌──────▼──────┐    ┌──────▼──────────┐
     │   troika   │    │   lattice   │    │ (re-export only) │
     │            │    │             │    └─────────────────┘
     │ Troika-243 │    │ NTRU KEM    │
     │ Troika-384 │    │ Dilithium   │
     │ Sponge     │    │ Signatures  │
     └─────┬──────┘    └──────┬──────┘
           │                  │
           └────────┬─────────┘
                    │
          ┌─────────▼─────────┐
          │  ternary-backend  │
          │                   │
          │ TernaryBackend    │
          │ trait              │
          │                   │
          │ ┌───────────────┐ │
          │ │   Portable    │ │
          │ │  (Vec<Trit>)  │ │
          │ └───────────────┘ │
          │ ┌───────────────┐ │
          │ │     SIMD      │ │
          │ │ (AVX2/NEON)   │ │
          │ └───────────────┘ │
          │ ┌───────────────┐ │
          │ │    Future     │ │
          │ │  (HW trait)   │ │
          │ └───────────────┘ │
          └───────────────────┘
```

## Design Decisions

### DD-001: Own Trit type, not parakeet-veritas dependency

**Decision**: Define `Trit` locally in `ternary-backend`, provide `From` conversion for interop.

**Why**: parakeet-crypto must be usable by any Rust project (BREEZE, Eclipse Gold, third parties) without pulling in Parakeet-Code's judgment system. Zero external dependencies for the core crypto.

**Trade-off**: Two `Trit` types exist in the Mavioni ecosystem. The `From` impl makes this seamless.

### DD-002: 2-bit trit packing

**Decision**: Encode trits as 2 bits (Neg=0b10, Zero=0b00, Pos=0b01) in `u64` words.

**Why**: 
- 32 trits per `u64`, 128 per AVX2 register
- Negation is a bit swap (cheap)
- Addition via carry-propagation on bit planes
- The unused encoding `0b11` is a free error sentinel

**Alternative considered**: 5 trits per byte (3⁵=243, fits in u8). This is denser for storage (used in wire format) but slower for computation — you need division/modulo to extract individual trits.

### DD-003: Trait-based backend, not generic parameter

**Decision**: `Box<dyn TernaryBackend>` with runtime selection, not `struct Troika<B: TernaryBackend>`.

**Why**: 
- Runtime CPU detection (AVX2 may or may not be available)
- Simpler API — users don't need to thread a type parameter everywhere
- Benchmarks show dynamic dispatch overhead is <1% for crypto-sized operations (thousands of trits)

**Alternative considered**: Generic parameter `B: TernaryBackend`. Better for inlining, but forces users to choose backend at compile time or propagate generics through their entire codebase.

### DD-004: Troika parameters from IOTA specification

**Decision**: Use IOTA's published Troika parameters (729-trit state, 24 rounds, published S-box).

**Why**: Troika has peer-reviewed cryptanalysis. Inventing new parameters would require our own security analysis. We adopt proven parameters and focus engineering effort on the backend implementation.

**Deviation**: Our byte-to-trit conversion and sponge padding differ from IOTA's (which assumed native trit input). This is a necessary adaptation for binary-world interoperability.

### DD-005: Powers of 3 for lattice modulus

**Decision**: Use q = 3⁶ (729) or 3⁷ (2187) for Dilithium instead of prime q.

**Why**: Modular reduction mod 3^k is trit truncation — essentially free. Prime modulus requires actual division. This is the key insight that makes ternary lattice crypto faster.

**Risk**: Non-standard parameter choice. Security analysis assumes the Ring-LWE problem remains hard for these moduli. Published research (Peikert, Lyubashevsky) supports hardness for power-of-prime moduli, but this specific choice needs validation.

### DD-006: Constant-time operations

**Decision**: All operations touching secret data must be constant-time.

**Why**: Side-channel attacks on crypto are well-documented. Variable-time operations leak secret key material through timing.

**Implementation**: 
- Portable backend: conditional moves instead of branches on secret values
- SIMD backend: inherently constant-time (same instructions regardless of data)
- Zeroization via `zeroize` crate for secret key cleanup

### DD-007: Compact wire format (TritPack)

**Decision**: 5 trits per byte for network/storage encoding, 2 bits per trit for computation.

**Why**: Two different density/speed trade-offs for two different use cases.
- Computation: 2 bits/trit = fast individual access, SIMD-friendly
- Storage/wire: 5 trits/byte = 20% smaller, worth the decode cost for network savings

**Impact on gas fees**: Smaller transactions = less bandwidth = lower fees. A 100-trit transaction payload is 20 bytes in TritPack vs 25 bytes in naive 2-bit packing.

## Module Boundaries

| Crate | Responsibilities | Does NOT do |
|-------|-----------------|-------------|
| `ternary-backend` | Trit type, TritVec, packing, backend trait, portable impl, SIMD impl | Any crypto |
| `troika` | Sponge construction, S-box, round function, hash API | Key management, signing |
| `lattice` | NTRU KEM, Dilithium sign/verify, polynomial sampling | Hashing (delegates to troika) |
| `parakeet-crypto` | Re-exports, prelude, version pinning | No logic of its own |

## Data Flow: Signing a Message

```
Message (bytes)
    │
    ▼
byte_to_trits()              [ternary-backend]
    │
    ▼
TroikaHasher::absorb()       [troika]
TroikaHasher::squeeze()
    │
    ▼
message_hash (TritVec)
    │
    ▼
dilithium_sign(sk, hash)     [lattice]
    │  uses: poly_mul_ring()  [ternary-backend]
    │  uses: troika_243()     [troika]
    │
    ▼
Signature (TritVec)
    │
    ▼
tritpack_encode()             [ternary-backend]
    │
    ▼
Wire bytes (compact)
```
