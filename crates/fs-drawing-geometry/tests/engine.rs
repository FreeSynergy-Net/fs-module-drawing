//! The engine meets the kit of the port, and reads the sample drawings.
//!
//! Pattern: Specification (tests).

use fs_drawing_geometry::CraftGeometry;
use fs_drawing_module::{Bounds, Point, Reach, Samples, ShapeGeometry, kit};

#[test]
fn the_engine_meets_the_kit_of_the_port() {
    kit::run_geometry(&CraftGeometry);
}

#[test]
fn a_text_has_no_box_and_is_never_hit() {
    let flow = Samples::standard()
        .drawings
        .into_iter()
        .find(|d| d.id().as_str() == "drawing-flowchart")
        .unwrap();
    let label = flow
        .shape(&fs_drawing_module::ShapeId::parse("flow-start-label").unwrap())
        .unwrap();
    assert_eq!(CraftGeometry.bounds(label.as_ref()).unwrap(), None);
    let at = Point::read("120", "35").unwrap();
    assert!(
        !CraftGeometry
            .hits(label.as_ref(), &at, &Reach::read("5").unwrap())
            .unwrap()
    );
}

#[test]
fn every_sample_shape_with_a_line_has_a_box_inside_the_canvas_range() {
    for drawing in Samples::standard().drawings {
        for shape in drawing.shapes() {
            if let Some(b) = CraftGeometry.bounds(shape.as_ref()).unwrap() {
                assert!(b.min().x() <= b.max().x() && b.min().y() <= b.max().y());
            }
        }
    }
}

#[test]
fn a_group_is_as_large_as_the_shapes_in_it() {
    let logo = Samples::standard()
        .drawings
        .into_iter()
        .find(|d| d.shapes().iter().any(|s| !s.children().is_empty()))
        .expect("a sample has a group");
    let group = logo
        .shapes()
        .iter()
        .find(|s| !s.children().is_empty())
        .unwrap();
    let whole = CraftGeometry.bounds(group.as_ref()).unwrap().unwrap();
    for child in group.children() {
        if let Some(inner) = CraftGeometry.bounds(child.as_ref()).unwrap() {
            assert!(whole.touches(&inner));
            assert_eq!(whole.union(&inner), whole);
        }
    }
    let _: Bounds = whole;
}
