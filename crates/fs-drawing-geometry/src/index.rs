//! The spatial index: which shapes lie in an area. In memory, no I/O.
//!
//! Pattern: Facade over `rstar` behind a trait - one R-tree over the boxes of the shapes plus a map id -> entry so an update removes
//! the old box exactly. Moved from fs-draw c4ec0c13 (tag v0.0.2), `src/spatial.rs`: one drawing is one tree, so the page level is
//! gone; ids are shape ids and boxes the exact `Bounds` of the module. The floating point of the R-tree stays private.

use std::collections::HashMap;

use fs_drawing_module::{Bounds, ShapeId};
use rstar::{AABB, RTree, RTreeObject};

use crate::edge::float;

/// Which shapes lie in an area of the canvas.
pub trait ShapeIndex {
    /// Puts a shape with its box in, replacing an earlier entry of the same id.
    fn put(&mut self, id: ShapeId, bounds: Bounds);

    /// Takes a shape out.
    fn take(&mut self, id: &ShapeId);

    /// The ids whose box touches `area`, in no fixed order.
    fn touching(&self, area: &Bounds) -> Vec<ShapeId>;

    /// Every id.
    fn all(&self) -> Vec<ShapeId>;

    /// The box kept for a shape.
    fn bounds_of(&self, id: &ShapeId) -> Option<&Bounds>;

    /// How many shapes are in.
    fn len(&self) -> usize;

    /// Whether there are none.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: ShapeId,
    bounds: Bounds,
    area: [[f64; 2]; 2],
}

impl RTreeObject for Entry {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_corners(self.area[0], self.area[1])
    }
}

fn area_of(b: &Bounds) -> [[f64; 2]; 2] {
    [
        [float(b.min().x()), float(b.min().y())],
        [float(b.max().x()), float(b.max().y())],
    ]
}

/// The index over an R-tree.
#[derive(Default)]
pub struct RStarIndex {
    tree: RTree<Entry>,
    entries: HashMap<ShapeId, Entry>,
}

impl RStarIndex {
    /// An empty index.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl ShapeIndex for RStarIndex {
    fn put(&mut self, id: ShapeId, bounds: Bounds) {
        self.take(&id);
        let entry = Entry {
            area: area_of(&bounds),
            id: id.clone(),
            bounds,
        };
        self.tree.insert(entry.clone());
        self.entries.insert(id, entry);
    }

    fn take(&mut self, id: &ShapeId) {
        if let Some(old) = self.entries.remove(id) {
            self.tree.remove(&old);
        }
    }

    fn touching(&self, area: &Bounds) -> Vec<ShapeId> {
        let [low, high] = area_of(area);
        self.tree
            .locate_in_envelope_intersecting(AABB::from_corners(low, high))
            .map(|e| e.id.clone())
            .collect()
    }

    fn all(&self) -> Vec<ShapeId> {
        self.tree.iter().map(|e| e.id.clone()).collect()
    }

    fn bounds_of(&self, id: &ShapeId) -> Option<&Bounds> {
        self.entries.get(id).map(|e| &e.bounds)
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}
