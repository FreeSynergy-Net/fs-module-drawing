//! The engine craft-geom behind the port `ShapeGeometry`.
//!
//! Pattern: Adapter (Object Adapter) - a shape tells its outline as exact path data; the engine reads it into its own path and
//! answers box and hit; the answer is turned into the module's exact types here. Nothing of the engine's types is public.
//! Deviation: the numbers inside the engine are floating point (its math); only the edge is exact.

use craft_geom::hit::{fill_contains, stroke_contains};
use craft_geom::kurbo::Shape as _;
use craft_geom::{BezPath, FillRule};
use fs_drawing_module::{Bounds, DrawingProblem, Point, Reach, Shape, ShapeGeometry};

use crate::edge::{engine_point, float, point};

/// The geometry of shapes by craft-geom.
#[derive(Clone, Copy, Debug, Default)]
pub struct CraftGeometry;

fn path_of(shape: &dyn Shape) -> Result<Option<BezPath>, DrawingProblem> {
    let Some(outline) = shape.outline() else {
        return Ok(None);
    };
    BezPath::from_svg(&outline.to_string())
        .map(Some)
        .map_err(|why| DrawingProblem::PathBad(why.to_string()))
}

impl ShapeGeometry for CraftGeometry {
    fn bounds(&self, shape: &dyn Shape) -> Result<Option<Bounds>, DrawingProblem> {
        let mut found = match path_of(shape)? {
            Some(path) => {
                let b = path.bounding_box();
                Some(Bounds::between(
                    point(craft_geom::Point::new(b.x0, b.y0))?,
                    point(craft_geom::Point::new(b.x1, b.y1))?,
                )?)
            }
            None => None,
        };
        for child in shape.children() {
            if let Some(inner) = self.bounds(child.as_ref())? {
                found = Some(found.map_or(inner.clone(), |b| b.union(&inner)));
            }
        }
        Ok(found)
    }

    fn hits(&self, shape: &dyn Shape, at: &Point, reach: &Reach) -> Result<bool, DrawingProblem> {
        if let Some(path) = path_of(shape)? {
            let p = engine_point(at)?;
            if fill_contains(&path, FillRule::NonZero, p)
                || stroke_contains(&path, 0.0, float(reach.distance())?, p)
            {
                return Ok(true);
            }
        }
        for child in shape.children() {
            if self.hits(child.as_ref(), at, reach)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
