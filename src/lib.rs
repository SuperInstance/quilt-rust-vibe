//! Quilt cell-fabric runtime.
//!
//! A cell has:
//! - 16 signed Q1.15 dials (range -32768..32767)
//! - a 64-bit id
//! - a list of neighbor ids
//!
//! The 5 opcodes are:
//! - BIND(cell, dials)  — sets the dials, idempotent
//! - LINK(c1, c2)       — adds an undirected edge
//! - EFFECT(cell)       — propagates dial[0] to neighbors
//! - VIEW(cell)         — returns dials
//! - TICK(fabric)       — advances all dials by 1 in alternating direction
//!
//! The state hash is FNV-1a 64-bit over the canonical serialization
//! (type(1) + id(8) + dials(32) + neighbors(8*N)).
//!
//! # Example
//!
//! ```
//! use quilt_rust_vibe::{Fabric, state_hash, fabric_hash};
//!
//! let mut fabric = Fabric::new();
//!
//! // BIND two cells, LINK them, then EFFECT to propagate.
//! fabric.bind(1, [100; 16]);
//! fabric.bind(2, [0; 16]);
//! fabric.link(1, 2);
//! fabric.effect(1);                    // cell 1's dial[0]=100 → cell 2
//! assert_eq!(fabric.view(2).unwrap()[0], 100);
//!
//! // TICK advances all dials, alternating direction.
//! fabric.tick();                       // +1
//! assert_eq!(fabric.view(1).unwrap()[0], 101);
//!
//! // State hashes are deterministic.
//! let h1 = state_hash(&fabric.cells[&1]);
//! let h2 = state_hash(&fabric.cells[&1]);
//! assert_eq!(h1, h2);
//! let fh = fabric_hash(&fabric);
//! assert_ne!(fh, 0);
//! ```

#![deny(unsafe_code)]

/// FNV-1a 64-bit constants.
pub const FNV_OFFSET: u64 = 0xcbf29ce484222325;
pub const FNV_PRIME: u64 = 0x100000001b3;

/// Number of dials per cell.
pub const DIALS: usize = 16;

/// Canonical type tag for a cell in the state hash.
pub const CELL_TYPE: u8 = 0x01;

/// A single Quilt cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub id: u64,
    pub dials: [i16; DIALS],
    pub neighbors: Vec<u64>,
}

impl Cell {
    /// Construct a new cell with the given id and dials. Neighbors start empty.
    pub fn new(id: u64, dials: [i16; DIALS]) -> Self {
        Self {
            id,
            dials,
            neighbors: Vec::new(),
        }
    }
}

/// A fabric: a collection of cells keyed by id, plus a tick direction flag.
#[derive(Debug, Clone, Default)]
pub struct Fabric {
    pub cells: std::collections::HashMap<u64, Cell>,
    /// Direction for the next TICK: true => +1, false => -1.
    /// Alternates each TICK (starts true).
    pub tick_up: bool,
}

impl Fabric {
    pub fn new() -> Self {
        Self {
            cells: std::collections::HashMap::new(),
            tick_up: true,
        }
    }

    /// BIND(cell, dials): set the dials of an existing cell (or insert a new
    /// one). Idempotent.
    pub fn bind(&mut self, id: u64, dials: [i16; DIALS]) {
        match self.cells.get_mut(&id) {
            Some(c) => c.dials = dials,
            None => {
                self.cells.insert(id, Cell::new(id, dials));
            }
        }
    }

    /// LINK(c1, c2): add an undirected edge between two cells.
    pub fn link(&mut self, a: u64, b: u64) {
        if a == b {
            return;
        }
        // Ensure both cells exist with default dials.
        self.cells
            .entry(a)
            .or_insert_with(|| Cell::new(a, [0; DIALS]));
        self.cells
            .entry(b)
            .or_insert_with(|| Cell::new(b, [0; DIALS]));
        let ca = self.cells.get_mut(&a).unwrap();
        if !ca.neighbors.contains(&b) {
            ca.neighbors.push(b);
        }
        let cb = self.cells.get_mut(&b).unwrap();
        if !cb.neighbors.contains(&a) {
            cb.neighbors.push(a);
        }
    }

    /// EFFECT(cell): propagate dial[0] to neighbors by adding it to their
    /// dial[0]. Saturates at the i16 bounds.
    pub fn effect(&mut self, id: u64) {
        let v = match self.cells.get(&id) {
            Some(c) => c.dials[0],
            None => return,
        };
        let neighbor_ids: Vec<u64> = match self.cells.get(&id) {
            Some(c) => c.neighbors.clone(),
            None => return,
        };
        for nb in neighbor_ids {
            if let Some(c) = self.cells.get_mut(&nb) {
                c.dials[0] = saturating_add_i16(c.dials[0], v);
            }
        }
    }

    /// VIEW(cell): return a copy of the dials.
    pub fn view(&self, id: u64) -> Option<[i16; DIALS]> {
        self.cells.get(&id).map(|c| c.dials)
    }

    /// TICK(fabric): advance all dials of all cells by +1 or -1, alternating
    /// direction each call. Saturates at i16 bounds.
    pub fn tick(&mut self) {
        let dir: i16 = if self.tick_up { 1 } else { -1 };
        self.tick_up = !self.tick_up;
        for c in self.cells.values_mut() {
            for d in c.dials.iter_mut() {
                *d = saturating_add_i16(*d, dir);
            }
        }
    }
}

/// Saturating i16 add: -32768 and 32767 are the rails.
fn saturating_add_i16(a: i16, b: i16) -> i16 {
    match a.checked_add(b) {
        Some(v) => v,
        None => {
            if b > 0 {
                i16::MAX
            } else {
                i16::MIN
            }
        }
    }
}

/// Compute FNV-1a 64-bit over an arbitrary byte slice.
pub fn fnv1a_64(mut data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    while let Some((&b, rest)) = data.split_first() {
        data = rest;
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// Canonical serialization of a cell for hashing:
///   type(1) || id(8 LE) || dials(32 LE) || neighbors(8*N LE)
pub fn canonical_bytes(cell: &Cell) -> Vec<u8> {
    let mut buf = Vec::with_capacity(1 + 8 + 2 * DIALS + 8 * cell.neighbors.len());
    buf.push(CELL_TYPE);
    buf.extend_from_slice(&cell.id.to_le_bytes());
    for d in cell.dials.iter() {
        // Store the i16 bits as-is (two's complement, little-endian).
        buf.extend_from_slice(&d.to_le_bytes());
    }
    for n in cell.neighbors.iter() {
        buf.extend_from_slice(&n.to_le_bytes());
    }
    buf
}

/// State hash of a single cell.
pub fn state_hash(cell: &Cell) -> u64 {
    fnv1a_64(&canonical_bytes(cell))
}

/// State hash of a whole fabric: a single FNV-1a stream over the concatenated
/// canonical serializations of all cells, in deterministic (id-sorted) order.
pub fn fabric_hash(fabric: &Fabric) -> u64 {
    let mut h = FNV_OFFSET;
    let mut ids: Vec<u64> = fabric.cells.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let cell = &fabric.cells[&id];
        let bytes = canonical_bytes(cell);
        for b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(FNV_PRIME);
        }
    }
    h
}
