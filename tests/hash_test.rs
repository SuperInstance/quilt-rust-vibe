//! Verify that the runtime produces the byte-exact expected hash
//! 0xe435d91d6d92a1d8 for a cell with id=1,
//! dials=[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16], neighbors=[2,3,4].

use quilt_rust_vibe::{fabric_hash, state_hash, Cell, Fabric};

const EXPECTED: u64 = 0xe435d91d6d92a1d8;

fn test_cell() -> Cell {
    let dials: [i16; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let mut c = Cell::new(1, dials);
    c.neighbors = vec![2, 3, 4];
    c
}

#[test]
fn state_hash_matches_expected() {
    let cell = test_cell();
    let h = state_hash(&cell);
    assert_eq!(
        h, EXPECTED,
        "state hash mismatch: got {:#018x}, expected {:#018x}",
        h, EXPECTED
    );
}

#[test]
fn fabric_hash_equals_per_cell_hash_when_only_one_cell() {
    // fabric_hash over a single-cell fabric must equal state_hash for that
    // cell. (When LINKs create extra cells, fabric_hash necessarily changes.)
    let mut f = Fabric::new();
    f.bind(1, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    let cell = f.cells.get(&1).unwrap().clone();
    let h = fabric_hash(&f);
    assert_eq!(h, state_hash(&cell));
}

#[test]
fn bind_then_link_then_view() {
    let mut f = Fabric::new();
    f.bind(1, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    f.link(1, 2);
    f.link(1, 3);
    f.link(1, 4);
    let v = f.view(1).expect("cell 1 must exist");
    assert_eq!(v, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
}

#[test]
fn effect_propagates_dial0_to_neighbors() {
    let mut f = Fabric::new();
    f.bind(1, [10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    f.bind(2, [0; 16]);
    f.bind(3, [0; 16]);
    f.bind(4, [0; 16]);
    f.link(1, 2);
    f.link(1, 3);
    f.link(1, 4);
    f.effect(1);
    assert_eq!(f.view(2).unwrap()[0], 10);
    assert_eq!(f.view(3).unwrap()[0], 10);
    assert_eq!(f.view(4).unwrap()[0], 10);
}

#[test]
fn tick_alternates_direction() {
    let mut f = Fabric::new();
    f.bind(1, [0; 16]);
    f.tick();
    assert_eq!(f.view(1).unwrap()[0], 1);
    f.tick();
    assert_eq!(f.view(1).unwrap()[0], 0);
    f.tick();
    assert_eq!(f.view(1).unwrap()[0], 1);
}

#[test]
fn bind_is_idempotent() {
    let mut f = Fabric::new();
    f.bind(1, [1; 16]);
    f.bind(1, [2; 16]);
    assert_eq!(f.view(1).unwrap(), [2; 16]);
}
