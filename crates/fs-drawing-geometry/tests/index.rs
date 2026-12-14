//! The spatial index against brute force.
//!
//! Moved from fs-draw c4ec0c13 (tag v0.0.2), tests/spatial.rs `index_matches_brute_force_after_edits`. Adapted: the board, the page,
//! the rotation and the editor are gone (a drawing has shapes with exact boxes), the edits are put/take on the index itself.
//! Dropped from that file: `index_matches_brute_force_after_apply_remote` (merge of two replicas stays in the legacy repo) and
//! `bounds_of_a_rotated_element_cover_its_corners` (a shape has no angle in this module).
//!
//! Pattern: Specification (tests).

use std::collections::BTreeSet;

use fs_drawing_geometry::{RStarIndex, ShapeIndex};
use fs_drawing_module::{Bounds, Point, ShapeId};
use proptest::prelude::*;

type Spec = (i16, i16, u16, u16);

fn id(n: usize) -> ShapeId {
    ShapeId::parse(&format!("s{n}")).unwrap()
}

fn bounds(spec: Spec) -> Bounds {
    let (left, top, wide, high) = (
        i32::from(spec.0),
        i32::from(spec.1),
        i32::from(spec.2),
        i32::from(spec.3),
    );
    Bounds::between(
        Point::read(&left.to_string(), &top.to_string()).unwrap(),
        Point::read(&(left + wide).to_string(), &(top + high).to_string()).unwrap(),
    )
    .unwrap()
}

proptest! {
    #[test]
    fn index_matches_brute_force_after_edits(
        specs in prop::collection::vec((-200i16..200, -200i16..200, 0u16..80, 0u16..80), 1..16),
        ops in prop::collection::vec((0u8..2, 0usize..16, -150i16..150, -150i16..150), 0..12),
        areas in prop::collection::vec((-250i16..250, -250i16..250, 0u16..200, 0u16..200), 1..4),
    ) {
        let mut index = RStarIndex::new();
        let mut model: Vec<Option<Bounds>> = Vec::new();
        for (n, s) in specs.iter().enumerate() {
            index.put(id(n), bounds(*s)).unwrap();
            model.push(Some(bounds(*s)));
        }
        for (kind, i, shift_x, shift_y) in ops {
            let n = i % specs.len();
            if kind % 2 == 0 {
                index.take(&id(n));
                model[n] = None;
            } else {
                let moved = bounds((shift_x, shift_y, 30, 5));
                index.put(id(n), moved.clone()).unwrap();
                model[n] = Some(moved);
            }
        }
        for a in areas {
            let area = bounds(a);
            let want: BTreeSet<ShapeId> = model.iter().enumerate()
                .filter(|(_, b)| b.as_ref().is_some_and(|b| b.touches(&area)))
                .map(|(n, _)| id(n)).collect();
            let got: BTreeSet<ShapeId> = index.touching(&area).unwrap().into_iter().collect();
            prop_assert_eq!(got, want);
        }
        let live: BTreeSet<ShapeId> = model.iter().enumerate().filter(|(_, b)| b.is_some()).map(|(n, _)| id(n)).collect();
        prop_assert_eq!(index.all().into_iter().collect::<BTreeSet<_>>(), live.clone());
        prop_assert_eq!(index.len(), live.len());
    }
}

#[test]
fn an_empty_index_finds_nothing_and_a_put_replaces_the_old_box() {
    let mut index = RStarIndex::new();
    assert!(index.is_empty());
    index.put(id(1), bounds((0, 0, 10, 10))).unwrap();
    index.put(id(1), bounds((100, 100, 10, 10))).unwrap();
    assert_eq!(index.len(), 1);
    assert_eq!(
        index.touching(&bounds((0, 0, 20, 20))).unwrap(),
        Vec::<ShapeId>::new()
    );
    assert_eq!(
        index.touching(&bounds((95, 95, 20, 20))).unwrap(),
        vec![id(1)]
    );
    assert_eq!(index.bounds_of(&id(1)), Some(&bounds((100, 100, 10, 10))));
}
