# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-24

### Added

- Initial crates.io release.
- `Cell` — 16 signed Q1.15 dials, 64-bit id, neighbor list.
- `Fabric` — cell collection with the 5 Quilt opcodes:
  BIND, LINK, EFFECT, VIEW, TICK.
- FNV-1a 64-bit state hashing with canonical serialization
  (type + id + dials + neighbors, id-sorted for fabrics).
- Saturating i16 arithmetic throughout.
- 6 unit tests, 1 doctest.
- `#![deny(unsafe_code)]` — no unsafe blocks.

[0.1.0]: https://github.com/SuperInstance/quilt-rust-vibe/releases/tag/v0.1.0
