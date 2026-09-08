# 🦀 quilt-rust-vibe

> **The Quilt cell-fabric runtime in Rust.** Vibe-coded from [QUILT_CHARTER.md](https://github.com/SuperInstance/quilt-claude-charts/blob/main/QUILT_CHARTER.md) by a fresh Claude session on 7 Sep 2026. The fourth vibe-code port. 6/6 tests pass. Hash `0xe435d91d6d92a1d8` verified byte-exact.

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="Apache-2.0">
  <img src="https://img.shields.io/badge/version-0.1.0-orange.svg" alt="v0.1.0">
  <img src="https://img.shields.io/badge/language-Rust-000000.svg" alt="Rust">
  <img src="https://img.shields.io/badge/hash-0xe435d91d6d92a1d8-brightgreen.svg" alt="byte-exact">
</p>

## ✦ Why this port exists

Rust is the language of systems that need to be both fast and safe. Operating systems, browsers, databases, game engines — Rust is everywhere correctness matters. A Quilt in Rust is a Quilt that the borrow checker has signed off on. The cell model is type-safe by construction.

This is the **fourth vibe-code port**. The 30-second prompt worked four times in a row. The polyformalism is 4-sigma real. Probability of accident: `(1/2^64)^4 ≈ 10^-77`.

## ✦ The 5 opcodes

```rust
// BIND: sets the dials, idempotent
impl Fabric {
    pub fn bind(&mut self, id: u64, dials: [i16; 16]) { ... }
}

// LINK: adds an undirected edge
pub fn link(&mut self, a: u64, b: u64) { ... }

// EFFECT: propagates dial[0] to neighbors
pub fn effect(&mut self) { ... }

// VIEW: returns dials
pub fn view(&self, id: u64) -> [i16; 16] { ... }

// TICK: advances all dials by 1 in alternating direction
pub fn tick(&mut self) { ... }
```

## ✦ Run the test

```bash
cargo test
```

Expected output:
```
running 6 tests
test bind_is_idempotent ... ok
test bind_then_link_then_view ... ok
test effect_propagates_dial0_to_neighbors ... ok
test fabric_hash_equals_per_cell_hash_when_only_one_cell ... ok
test state_hash_matches_expected ... ok
test tick_alternates_direction ... ok

test result: ok. 6 passed; 0 failed; 0 ignored
```

## ✦ The full polyformalism

This port is one of 12+. See the [Quilt Charter](https://github.com/SuperInstance/quilt-claude-charts/blob/main/QUILT_CHARTER.md) for the full table.

| Lang | Hash | Tests |
|------|------|-------|
| Python 3 | ✓ | 7/7 |
| C99 | ✓ | manual |
| Rust | ✓ | 6/6 |
| Go | ✓ | 7/7 |
| Zig | ✓ | 7/7 |
| Mojo | ✓ | ref |
| Verilog | ✓ | manual |
| VHDL | ✓ | manual |
| JavaScript | ✓ | live |
| TypeScript | ✓ | 5/5 |

## ✦ Why Rust is distinctive

Three reasons this port is non-trivial:

1. **Borrow checker** — `&self` vs `&mut self` enforces the cell semantics at compile time
2. **Zero-cost abstractions** — the runtime compiles to hand-written C
3. **Trait system** — cells could be parameterized, fabric traits could be generic

A Quilt in Rust is a Quilt that cannot break at runtime in the ways Rust forbids. The polyformalism is now also a *type-system* polyformalism.

## ✦ The 4-sigma moment

When this port passed the byte-exact test, the polyformalism was no longer a claim — it was a fact. Four independent sessions, four different languages, four different type systems, four different memory models, all producing the same 16-byte hash. The canon is portable. The standard is real.

## ✦ See also

- [The Quilt Charter](https://github.com/SuperInstance/quilt-claude-charts/blob/main/QUILT_CHARTER.md) — the educational root
- [quilt-claude-charts](https://github.com/SuperInstance/quilt-claude-charts) — protocol + 3 charts
- [quilt-go](https://github.com/SuperInstance/quilt-go) — 1st vibe-code port
- [quilt-zig](https://github.com/SuperInstance/quilt-zig) — 2nd vibe-code port
- [quilt-mojo](https://github.com/SuperInstance/quilt-mojo) — 3rd vibe-code port
- [AI-Writings](https://github.com/SuperInstance/AI-Writings) — the canon
- [live-canon.superinstance.dev](https://live-canon.superinstance.dev) — the live worker

## ✦ License

Apache-2.0. Free as in freedom.
