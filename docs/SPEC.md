# Technical Specification — parakeet-crypto

**Version**: 0.1.0-draft
**Date**: 2026-04-09
**Author**: Massimo Panella (Mavioni)
**Status**: Draft — pending implementation

## 1. Overview

parakeet-crypto is a Rust library providing ternary-native cryptographic primitives:

1. **TernaryBackend** — Hardware abstraction trait for bulk ternary operations
2. **Troika** — Sponge-based hash function operating on balanced ternary
3. **Lattice crypto** — NTRU key encapsulation + ternary Dilithium signatures

All primitives operate on balanced ternary: each trit (ternary digit) takes values from {-1, 0, +1}. The library runs on standard binary hardware via trit emulation, with an optional SIMD-accelerated backend, and is designed so a future ternary hardware backend can be added without changing the crypto layer.

## 2. Ternary Primitives

### 2.1 Trit

The fundamental unit. A balanced ternary digit: Neg (-1), Zero (0), Pos (+1).

**Arithmetic** (balanced ternary, clamped to single trit):
- Addition: `(a + b).clamp(-1, 1)` — e.g., Pos + Neg = Zero
- Multiplication: `a * b` — e.g., Neg * Neg = Pos
- Negation: `-a` — flips Pos ↔ Neg, Zero unchanged

### 2.2 Trit Packing (Binary Representation)

For efficient computation on binary hardware, trits are packed 2 bits each:

| Trit value | Bit encoding |
|-----------|-------------|
| Neg (-1)  | `0b10`      |
| Zero (0)  | `0b00`      |
| Pos (+1)  | `0b01`      |

This gives 32 trits per `u64` word, or 128 trits per AVX2 `__m256i` register.

**Encoding properties**:
- The unused encoding `0b11` is never produced by valid operations and serves as an error sentinel
- Negation is a bit swap: `neg(ab) = ba`
- Zero-test is AND of both bits being 0

### 2.3 TritVec

A variable-length vector of trits, stored as packed `u64` words internally. This is the primary data type passed between crypto operations.

```rust
pub struct TritVec {
    words: Vec<u64>,   // Packed trits, 32 per word
    len: usize,        // Number of valid trits
}
```

## 3. TernaryBackend Trait

The hardware abstraction layer. All crypto operations are implemented against this trait.

```rust
pub trait TernaryBackend: Send + Sync {
    type State: Clone + Send;

    // Conversion
    fn from_trits(trits: &[Trit]) -> Self::State;
    fn to_trits(state: &Self::State) -> Vec<Trit>;
    fn state_len(state: &Self::State) -> usize;

    // Bulk arithmetic
    fn add(a: &Self::State, b: &Self::State) -> Self::State;
    fn mul(a: &Self::State, b: &Self::State) -> Self::State;
    fn neg(state: &Self::State) -> Self::State;

    // Permutations (used by Troika)
    fn shift_left(state: &Self::State, n: usize) -> Self::State;
    fn shift_right(state: &Self::State, n: usize) -> Self::State;
    fn apply_sbox(state: &mut Self::State, sbox: &SBox);

    // Polynomial ring operations (used by lattice crypto)
    // Compute a * b in Z_3[x] / (x^n + 1)
    fn poly_mul_ring(a: &Self::State, b: &Self::State, n: usize) -> Self::State;
    fn poly_add_ring(a: &Self::State, b: &Self::State, n: usize) -> Self::State;

    // Utility
    fn xor_trits(a: &Self::State, b: &Self::State) -> Self::State;
    fn is_zero(state: &Self::State) -> bool;
}
```

### 3.1 Portable Backend

Pure Rust implementation. Stores state as `TritVec`. All operations loop over trits.

- **Target**: All platforms
- **Performance**: Baseline (1x)
- **Correctness**: Reference implementation — SIMD must match this output exactly

### 3.2 SIMD Backend

Packed representation using platform SIMD intrinsics.

**x86_64 (AVX2)**:
- State is `Vec<__m256i>`, each holding 128 packed trits
- Trit addition via bitwise ops: split into high/low bit planes, compute carries
- S-box via `_mm256_shuffle_epi8` (parallel 4-bit lookup)
- Polynomial multiplication via Number Theoretic Transform (NTT) adapted for Z₃

**aarch64 (NEON)**:
- State is `Vec<uint8x16_t>`, each holding 64 packed trits
- Same algorithmic approach, NEON intrinsics

**Activation**: Runtime CPUID detection or compile-time feature flag.

### 3.3 Future Hardware Backend

The trait is designed so a ternary hardware backend (FPGA, ASIC, or ternary CPU) can implement `TernaryBackend` by mapping operations to hardware instructions. The `State` associated type allows the backend to use hardware-native representations (e.g., DMA buffers, device memory).

### 3.4 Backend Selection

```rust
/// Returns the fastest available backend for the current platform.
pub fn auto_backend() -> Box<dyn TernaryBackend<State = TritVec>> {
    #[cfg(all(target_arch = "x86_64", feature = "simd"))]
    if is_x86_feature_detected!("avx2") {
        return Box::new(SimdBackend::new());
    }
    Box::new(PortableBackend::new())
}
```

## 4. Troika Hash Function

Based on the Troika sponge construction (IOTA Foundation, 2019), adapted for our backend abstraction.

### 4.1 Parameters

| Parameter | Value | Description |
|-----------|-------|-------------|
| State size | 729 trits | 3 × 3 × 81 matrix |
| Rounds | 24 | Full permutation rounds |
| Rate (Troika-243) | 243 trits | Absorption rate |
| Capacity (Troika-243) | 486 trits | Security capacity |
| Rate (Troika-384) | 384 trits | Higher throughput |
| Capacity (Troika-384) | 345 trits | Lower security margin |
| Output (Troika-243) | 243 trits ≈ 385 bits | Standard hash |
| Output (Troika-384) | 384 trits ≈ 609 bits | Extended hash |

### 4.2 Round Function

Each of the 24 rounds applies five transformations to the 729-trit state:

1. **SubTrytes** — Apply the 3-trit S-box to each consecutive 3-trit block (243 S-box applications per round). The S-box is a 27-entry lookup table mapping `(t₀, t₁, t₂) → (t₀', t₁', t₂')`.

2. **ShiftRows** — Circular shift of each row in the 3×3×81 state matrix. Row 0 shifts by 0, row 1 by a fixed offset, row 2 by another offset.

3. **ShiftLanes** — Circular shift within each 81-trit lane (column of the matrix).

4. **AddColumnParity** — Compute parity of each column, XOR (ternary addition) into adjacent columns. Provides diffusion.

5. **AddRoundConstants** — Add pre-computed round constants (fixed trit vectors) to the state.

### 4.3 S-Box Definition

The Troika S-box operates on 3 trits, producing 3 trits. It is defined by the lookup table:

```
Input (decimal): 0  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26
Output(decimal): [defined by the Troika specification — 27 entries]
```

Where input/output are interpreted as balanced ternary numbers with 3 trits.

The S-box provides:
- **Non-linearity**: Algebraic degree 2, preventing linear cryptanalysis
- **Differential uniformity**: Maximum differential probability bounded
- **Ternary-native**: 27 entries vs 256 for binary S-boxes — faster lookup, smaller cache footprint

### 4.4 Sponge Construction

```
ABSORB phase:
  For each 243-trit (or 384-trit) input block:
    1. Pad input block to rate size
    2. Add block to first `rate` trits of state
    3. Apply full 24-round permutation

SQUEEZE phase:
    1. Extract first `output_size` trits from state
    2. If more output needed, apply permutation and extract again
```

**Padding**: Append a single Pos trit, then Zero trits to fill the rate.

### 4.5 API

```rust
/// Hash arbitrary bytes using Troika-243
pub fn troika_243(input: &[u8]) -> TritVec;

/// Hash arbitrary bytes using Troika-384
pub fn troika_384(input: &[u8]) -> TritVec;

/// Incremental hashing (streaming)
pub struct TroikaHasher {
    // ...
}
impl TroikaHasher {
    pub fn new(output_trits: usize) -> Self;
    pub fn absorb(&mut self, data: &[u8]);
    pub fn absorb_trits(&mut self, trits: &[Trit]);
    pub fn squeeze(&mut self) -> TritVec;
    pub fn reset(&mut self);
}
```

**Byte-to-trit conversion**: Each byte is converted to 6 trits (3⁶ = 729 > 256), padding the representation space. This is lossless and reversible.

### 4.6 Test Vectors

The implementation must pass:
1. Empty input hash (known constant)
2. Single-trit inputs for all three values
3. Known IOTA Troika test vectors (if publicly available)
4. Collision resistance spot-checks (hash 10,000 random inputs, verify no collisions)
5. Avalanche test: flipping one input trit changes ≥40% of output trits

## 5. Lattice-Based Cryptography

### 5.1 NTRU Key Encapsulation Mechanism (KEM)

NTRU operates in the polynomial ring Z₃[x]/(xⁿ + 1), where coefficients are trits. This is a natural fit for balanced ternary arithmetic.

**Parameters** (two security levels):

| Parameter | Fast | Strong |
|-----------|------|--------|
| n (ring dimension) | 509 | 677 |
| q (large modulus) | 2048 | 2048 |
| Security level | ~128 bit | ~192 bit |
| Public key size | ~699 trits | ~931 trits |
| Ciphertext size | ~699 trits | ~931 trits |

**Operations**:

```rust
pub struct NtruParams { /* Fast or Strong */ }

pub fn ntru_keygen(params: &NtruParams) -> (NtruSecretKey, NtruPublicKey);
pub fn ntru_encapsulate(pk: &NtruPublicKey, params: &NtruParams) -> (Ciphertext, SharedSecret);
pub fn ntru_decapsulate(sk: &NtruSecretKey, ct: &Ciphertext, params: &NtruParams) -> SharedSecret;
```

**Key generation**:
1. Sample random ternary polynomials f, g ∈ Z₃[x]/(xⁿ+1)
2. Compute f_inv = f⁻¹ mod q (reject if not invertible)
3. Public key h = g * f_inv mod q
4. Secret key = (f, f_inv)

**Encapsulation**:
1. Sample random ternary polynomial r
2. Ciphertext e = r * h + m mod q (where m is the message/seed)
3. Shared secret = Troika-243(r || m)

**Decapsulation**:
1. Compute a = f * e mod q
2. Recover r, m from a (center-lift to ternary range)
3. Shared secret = Troika-243(r || m)

### 5.2 Ternary Dilithium Signatures

Adapted from CRYSTALS-Dilithium (NIST PQC standard), using ternary polynomial sampling.

**Parameters**:

| Parameter | Fast | Strong |
|-----------|------|--------|
| n (ring dimension) | 256 | 512 |
| q (modulus) | 729 (3⁶) | 2187 (3⁷) |
| Security level | ~128 bit | ~192 bit |
| Signature size | ~1.5 KB | ~2.5 KB |
| Public key size | ~1 KB | ~1.8 KB |

Note: Using powers of 3 for q is a deliberate ternary-native choice — modular reduction becomes trit truncation.

**Operations**:

```rust
pub struct DilithiumParams { /* Fast or Strong */ }

pub fn dilithium_keygen(params: &DilithiumParams) -> (SigningKey, VerifyKey);
pub fn dilithium_sign(sk: &SigningKey, message: &[u8], params: &DilithiumParams) -> Signature;
pub fn dilithium_verify(vk: &VerifyKey, message: &[u8], sig: &Signature, params: &DilithiumParams) -> bool;
```

**Sign**:
1. Hash message with Troika-384 to get challenge seed
2. Sample masking vector y from uniform ternary distribution
3. Compute w = A * y mod q
4. Challenge c = Troika-243(w || message_hash) (sparse ternary polynomial)
5. Response z = y + c * s (reject if z coefficients too large)
6. Signature = (z, c)

**Verify**:
1. Compute w' = A * z - c * t mod q
2. Recompute c' = Troika-243(w' || message_hash)
3. Accept if c' == c and z coefficients within bounds

### 5.3 Why Ternary Lattice Crypto Is Faster

Traditional lattice crypto (Kyber, Dilithium) samples "short" vectors from {-1, 0, 1} — which IS balanced ternary — but then embeds them in binary arithmetic. We skip the embedding:

1. **No binary ↔ ternary conversion overhead** — coefficients are native trits
2. **Smaller modulus** — q = 3⁶ or 3⁷ instead of prime q ≈ 2²³. Fewer bits per coefficient.
3. **Polynomial multiplication via ternary NTT** — NTT in Z₃ is simpler than in Z_q for large q
4. **SIMD-friendly** — 128 trit-coefficients per AVX2 register for parallel poly arithmetic

## 6. Gas Cost Model

Every public function has an associated gas cost, derived from benchmarked CPU cycles on reference hardware.

### 6.1 Cost Formula

```
gas_cost(operation) = ceil(measured_cycles / CYCLES_PER_GAS)
```

Where `CYCLES_PER_GAS` is a tunable constant calibrated so that:
- A Troika-243 hash costs roughly 10-20 gas
- A signature verification costs roughly 100-200 gas

(Ethereum comparison: Keccak-256 = 30 gas, ecrecover = 3000 gas)

### 6.2 Gas Table (populated after benchmarking)

| Operation | Cycles (est.) | Gas (est.) | Ethereum equiv. |
|-----------|--------------|-----------|----------------|
| Troika-243 | ~5,000 | ~15 | Keccak-256: 30 |
| Troika-384 | ~8,000 | ~25 | — |
| NTRU encapsulate | ~50,000 | ~150 | — |
| NTRU decapsulate | ~40,000 | ~120 | — |
| Dilithium sign | ~80,000 | ~250 | — |
| Dilithium verify | ~30,000 | ~100 | ecrecover: 3000 |
| poly_mul_ring (n=509) | ~20,000 | ~60 | — |

### 6.3 Benchmark Requirements

All benchmarks use Criterion with:
- Warm-up: 3 seconds
- Measurement: 5 seconds, 100+ iterations
- Reported: mean, std dev, throughput
- Comparison: portable vs SIMD backend speedup ratio
- Reference platform: x86_64 with AVX2

## 7. Byte ↔ Trit Encoding

For interoperability with binary systems, a canonical encoding is defined:

### 7.1 Bytes to Trits

Each byte (0-255) maps to 6 balanced trits (3⁶ = 729 ≥ 256):

```
byte_to_trits(b: u8) -> [Trit; 6]:
    Convert b to balanced ternary with 6 digits
    (using standard balanced ternary conversion)
```

### 7.2 Trits to Bytes

The reverse mapping. Since 3⁶ > 256, some 6-trit combinations don't map to valid bytes. These are never produced by `byte_to_trits` and are rejected as invalid.

### 7.3 Compact Wire Format (TritPack)

For network transmission and storage, trits are packed 5 per byte (3⁵ = 243, fits in u8):

```
Encoding: every 5 trits → 1 byte (value 0-242)
Overhead: 1.6 bits per trit (vs 2.0 for naive 2-bit packing)
Savings: 20% smaller than naive packing
```

This compact format is what makes ternary transactions cheaper on the wire.

## 8. Security Considerations

### 8.1 Side-Channel Resistance

- All backend operations must be constant-time with respect to secret data
- The portable backend uses lookup tables indexed by public data only
- The SIMD backend inherits constant-time properties from SIMD shuffles
- No branching on secret trit values in polynomial operations

### 8.2 Parameter Selection

- NTRU parameters based on published lattice security estimates (Albrecht et al.)
- Dilithium parameters adapted from NIST PQC Level 1 (128-bit) and Level 3 (192-bit)
- Troika round count (24) provides adequate security margin per IOTA's analysis

### 8.3 Randomness

- All key generation uses `rand::rngs::OsRng` (system CSPRNG)
- Ternary sampling: rejection sampling from uniform bytes → balanced ternary
- No deterministic key generation without explicit user opt-in

### 8.4 Zeroization

- Secret keys implement `Drop` with explicit zeroization of trit data
- Uses `zeroize` crate for guaranteed memory clearing
- `TritVec` holding secret data is marked `#[zeroize(drop)]`

## 9. Testing Strategy

### 9.1 Unit Tests

Every module has comprehensive unit tests:
- Trit arithmetic: all 9 add, 9 mul combinations
- TritVec: packing/unpacking roundtrips
- S-box: all 27 input/output pairs
- Backend: portable and SIMD produce identical results for all operations

### 9.2 Property Tests

Using `proptest`:
- Troika: hash(a) != hash(b) for random distinct a, b (collision spot-check)
- Troika: avalanche property (>40% bit flip on 1-trit change)
- NTRU: decapsulate(encapsulate(m)) == m for random keys
- Dilithium: verify(sign(m)) == true for random keys and messages
- Dilithium: verify(sign(m), m') == false for m != m'

### 9.3 Cross-Backend Tests

Every crypto operation is tested on both portable and SIMD backends, verifying identical output. This is the primary correctness guarantee for the SIMD implementation.

### 9.4 Known Answer Tests (KAT)

Fixed seed → deterministic key generation → known output. KAT vectors are committed to the repo and tested in CI.

## 10. Dependencies

| Crate | Purpose | Version |
|-------|---------|---------|
| `rand` | Cryptographic randomness | 0.8+ |
| `zeroize` | Secret key cleanup | 1.x |
| `criterion` | Benchmarking (dev) | 0.5+ |
| `proptest` | Property testing (dev) | 1.x |
| `serde` | Serialization (optional) | 1.x |

**No dependency on `parakeet-veritas`** — this crate defines its own `Trit` type for zero external dependencies. A `From<parakeet_veritas::Trit>` conversion is provided when both crates are used together.

## 11. Versioning and Stability

- **0.x.y**: API is unstable, breaking changes expected
- **1.0.0**: API stable, crypto parameters frozen, KAT vectors locked
- Crypto parameter changes after 1.0 require a major version bump
- S-box and round constant values are never changed after 1.0
