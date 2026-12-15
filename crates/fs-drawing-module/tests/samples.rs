//! The sample drawings are data: four drawings, no colour in them, every shape with a stable id.
//!
//! Pattern: Specification (tests) - the numbers are exact decimals, the styles are names.

use fs_drawing_module::{DrawingId, DrawingLimits, Samples, ShapeId, walk};

const DATA: &str = include_str!("../data/samples.toml");

#[test]
fn four_drawings_with_english_names_load() {
    let samples = Samples::standard();
    assert_eq!(samples.drawings.len(), 4);
    let names: Vec<String> = samples
        .drawings
        .iter()
        .map(|d| d.id().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "drawing-house",
            "drawing-traffic-light",
            "drawing-flowchart",
            "drawing-logo"
        ]
    );
}

#[test]
fn the_data_names_styles_and_never_colours() {
    for word in ["rgb(", "hsl(", "\"#"] {
        assert!(!DATA.contains(word), "{word}");
    }
}

#[test]
fn the_logo_counts_the_shapes_inside_its_groups() {
    let logo = Samples::standard()
        .drawings
        .into_iter()
        .find(|d| d.id() == &DrawingId::read("drawing-logo"))
        .unwrap();
    // mark, disc, wave, dots, dot-left, dot-right, name
    assert_eq!(logo.shape_count(), 7);
    assert_eq!(logo.shapes().len(), 2);
    let dot = logo
        .shape(&ShapeId::parse("logo-dot-right").unwrap())
        .unwrap();
    assert_eq!(dot.kind().word(), "ellipse");
    assert!(logo.shape(&ShapeId::parse("nothing").unwrap()).is_none());
    let mut order = Vec::new();
    for top in logo.shapes() {
        walk(top.as_ref(), &mut |s| order.push(s.id().to_string()));
    }
    assert_eq!(order[0], "logo-mark");
    assert_eq!(order[1], "logo-disc");
}

#[test]
fn geometry_stays_exact() {
    let house = &Samples::standard().drawings[0];
    let door = house.shape(&ShapeId::parse("house-door").unwrap()).unwrap();
    assert_eq!(
        door.summary().as_str(),
        "at 88.5,100 size 24x50 style fill.accent"
    );
}

fn with(shape: &str, limits: &str) -> Result<Samples, fs_drawing_module::DrawingProblem> {
    let data = format!(
        "[[drawing]]\nid = \"d\"\nname = {{ en = \"D\" }}\nwidth = \"10\"\nheight = \"10\"\nshapes = [ {shape} ]\n"
    );
    Samples::read(&data, DrawingLimits::read(limits).unwrap())
}

const LIMITS: &str = "max_shapes = 2\nmax_depth = 2\nmax_path_length = 20\nmax_path_commands = 10\nmax_path_points = 10\nmax_coordinate = \"1000\"\nmax_text_bytes = 100\n";

#[test]
fn the_rules_of_the_limits_are_kept() {
    let rect = |id: &str| {
        format!(
            "{{ kind = \"rect\", id = \"{id}\", style = \"stroke.default\", x = \"0\", y = \"0\", width = \"1\", height = \"1\" }}"
        )
    };
    assert!(with(&format!("{}, {}", rect("a"), rect("b")), LIMITS).is_ok());
    let three = format!("{}, {}, {}", rect("a"), rect("b"), rect("c"));
    assert!(matches!(
        with(&three, LIMITS),
        Err(fs_drawing_module::DrawingProblem::TooManyShapes)
    ));
    assert!(matches!(
        with(&format!("{}, {}", rect("a"), rect("a")), LIMITS),
        Err(fs_drawing_module::DrawingProblem::ShapeIdTwice(_))
    ));
    let deep = "{ kind = \"group\", id = \"g1\", children = [ { kind = \"group\", id = \"g2\", children = [ { kind = \"group\", id = \"g3\", children = [] } ] } ] }";
    assert!(matches!(
        with(
            deep,
            "max_shapes = 9\nmax_depth = 2\nmax_path_length = 20\nmax_path_commands = 10\nmax_path_points = 10\nmax_coordinate = \"1000\"\nmax_text_bytes = 100\n"
        ),
        Err(fs_drawing_module::DrawingProblem::TooDeep)
    ));
}

// New with the store: a shape writes itself as data and the kinds read it back as the same shape (so a store can keep it).
#[test]
fn every_sample_shape_writes_itself_and_reads_back_the_same() {
    use fs_drawing_module::{DrawingLimits, Samples, Shape, ShapeKinds, walk};
    let kinds = ShapeKinds::standard(DrawingLimits::standard());
    let mut seen = 0;
    for drawing in Samples::standard().drawings {
        for top in drawing.shapes() {
            walk(top.as_ref(), &mut |shape: &dyn Shape| {
                if shape.children().is_empty() {
                    let again = kinds.build(&shape.raw()).unwrap();
                    assert!(again.same_as(shape), "{}", shape.id());
                    seen += 1;
                }
            });
            let again = kinds.build(&top.raw()).unwrap();
            assert!(again.same_as(top.as_ref()), "{}", top.id());
        }
    }
    assert!(seen > 5);
}
