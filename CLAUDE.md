# CLAUDE.md — parakeet-crypto

## Boot Protocol

On every session start:

1. **Load Spec** — Read `docs/SPEC.md` (technical specification)
2. **Load Architecture** — Read `docs/ARCHITECTURE.md` (design decisions)
3. **Verify State** — Run `cargo build 2>&1 | tail -3` and `cargo test 2>&1 | tail -5`
4. **Check Benchmarks** — If `benches/` has content, run `cargo bench -- --quick`
5. **Resume** — Apply design decisions to current work

## Project Identity

- **Language**: Rust (edition 2024)
- **Workspace**: 4 crates (ternary-backend, troika, lattice, parakeet-crypto)
- **License**: GPLv3
- **Part of**: Mavioni ecosystem (Parakeet-Code, BREEZE OS, Eclipse Gold)

## Code Standards

- **Constant-time**: All operations on secret data must be constant-time. No branching on secret trit values.
- **Backend parity**: SIMD backend must produce identical output to portable backend for all inputs. Cross-backend tests enforce this.
- **Zeroization**: Secret keys use `zeroize` crate. All `Drop` impls clear sensitive memory.
- **No unsafe without justification**: SIMD intrinsics require unsafe. Each unsafe block must have a `// SAFETY:` comment explaining the invariant.
- **Test vectors are sacred**: Once a KAT vector is committed, changing it requires a major version bump and explicit rationale.

## Ternary Conventions

- Trit values: Neg (-1), Zero (0), Pos (+1)
- Packing: 2 bits per trit (Neg=0b10, Zero=0b00, Pos=0b01), 32 trits per u64
- Wire format: 5 trits per byte (TritPack), used for serialization only
- Balanced ternary arithmetic: addition clamps to {-1, 0, +1}

## Build Commands

```bash
cargo build                         # Dev build (portable backend)
cargo build --features simd         # With SIMD backend
cargo build --release               # Release build
cargo test                          # All tests
cargo test -p ternary-backend       # Backend tests only
cargo test -p troika                # Troika tests only
cargo test -p lattice               # Lattice tests only
cargo bench                         # Full benchmark suite
cargo bench --bench troika          # Troika benchmarks only
```

## Review Checklist (before committing)

1. Does the portable backend produce correct output? (unit tests)
2. Does the SIMD backend match the portable backend? (cross-backend tests)
3. Are secret values zeroized on drop? (check Drop impls)
4. Is the operation constant-time? (no branches on secrets)
5. Do benchmarks show expected performance? (no regressions)
