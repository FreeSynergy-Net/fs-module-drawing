//! A drawing as the tree a module hands to a format (the field names are those of the shapes of the module).

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::Node;

pub fn shape(kind: &str, id: &str, fields: &[(&str, &str)]) -> Node {
    let mut node = Node::new(kind, id);
    node.values = fields.iter().map(|(k, v)| Value::new(k, v)).collect();
    node
}

pub fn drawing(children: Vec<Node>) -> Node {
    let mut node = shape("drawing", "d1", &[("width", "200"), ("height", "160.5")]);
    node.children = children;
    node
}

pub fn sample() -> Node {
    let group = {
        let mut g = shape("group", "g1", &[("style", "stroke.default")]);
        g.children = vec![shape(
            "ellipse",
            "e2",
            &[
                ("style", "fill.accent"),
                ("cx", "60"),
                ("cy", "50.25"),
                ("rx", "40"),
                ("ry", "30"),
            ],
        )];
        g
    };
    drawing(vec![
        shape(
            "rect",
            "r1",
            &[
                ("style", "fill.surface"),
                ("x", "40"),
                ("y", "88.5"),
                ("width", "120"),
                ("height", "80"),
            ],
        ),
        shape(
            "ellipse",
            "e1",
            &[
                ("style", "fill.signal-amber"),
                ("cx", "50"),
                ("cy", "45"),
                ("rx", "20"),
                ("ry", "20"),
            ],
        ),
        shape(
            "line",
            "l1",
            &[
                ("style", "stroke.thick"),
                ("x1", "30"),
                ("y1", "70"),
                ("x2", "100.125"),
                ("y2", "20"),
            ],
        ),
        shape(
            "path",
            "p1",
            &[
                ("style", "stroke.default"),
                ("d", "M 25 55 C 40 30 55 80 70 55 A 5 5 0 1 0 80 60 Z"),
            ],
        ),
        shape(
            "diamond",
            "dm1",
            &[
                ("style", "fill.signal-red"),
                ("x", "10"),
                ("y", "20"),
                ("width", "30"),
                ("height", "50.5"),
            ],
        ),
        shape(
            "text",
            "t1",
            &[
                ("style", "stroke.default"),
                ("font", "font.body"),
                ("x", "12"),
                ("y", "13"),
                ("text.en", "Start & <end>"),
                ("text.de", "Anfang"),
            ],
        ),
        group,
    ])
}
