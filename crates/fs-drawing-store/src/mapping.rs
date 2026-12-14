//! A drawing as an object, and back.
//!
//! Pattern: Adapter (Projection) - the AS2 envelope carries the name (one language of it, for readers that know no more), `content`
//! the whole name with every language, the canvas and the shapes as the data files write them (each shape tells its own form, the
//! kinds of the module read it back); a reader of the object model sees a plain AS2 object of the type `Drawing`.

use std::collections::BTreeMap;

use fs_drawing_module::{
    CanvasSize, Drawing, DrawingId, DrawingLimits, DrawingName, DrawingProblem, RawShape, Revision,
    ShapeKinds, SharedShape,
};
use fs_objects::{Envelope, ObjectId, StoredObject};
use serde_json::{Value, json};

/// The AS2 type of a stored drawing.
pub(crate) const OBJECT_TYPE: &str = "Drawing";
/// The media type of the content.
const CONTENT_TYPE: &str = "application/vnd.freesynergy.drawing+json";

/// The name an envelope shows: the English one if the drawing has it, else the first.
fn shown(name: &DrawingName) -> String {
    let all = name.languages();
    all.get("en")
        .or_else(|| all.values().next())
        .cloned()
        .unwrap_or_default()
}

/// A new object for a drawing.
pub(crate) fn object_of(
    name: &DrawingName,
    canvas: &CanvasSize,
    shapes: &[SharedShape],
) -> StoredObject {
    StoredObject::new(
        Envelope::new(OBJECT_TYPE, &shown(name)),
        CONTENT_TYPE,
        content_of(name, canvas, shapes),
    )
}

/// The `content` of an object for a drawing.
pub(crate) fn content_of(name: &DrawingName, canvas: &CanvasSize, shapes: &[SharedShape]) -> Value {
    json!({
        "name": name.languages(),
        "width": canvas.extent().width().to_string(),
        "height": canvas.extent().height().to_string(),
        "shapes": shapes.iter().map(|s| s.raw()).collect::<Vec<RawShape>>(),
    })
}

/// The id of a drawing as the id of its object; an id that is none names no drawing.
pub(crate) fn object_id(id: &DrawingId) -> Result<ObjectId, DrawingProblem> {
    id.as_str()
        .parse()
        .map_err(|_| DrawingProblem::NotFound(id.clone()))
}

fn text<'a>(content: &'a Value, member: &str) -> Option<&'a str> {
    content.get(member).and_then(Value::as_str)
}

/// The drawing an object holds; a stored object that is no drawing, or whose content is damaged, is none.
pub(crate) fn drawing_of(
    object: &StoredObject,
    limits: &DrawingLimits,
) -> Result<Drawing, DrawingProblem> {
    let id = DrawingId::read(&object.envelope.id.to_string());
    if object.envelope.object_type != OBJECT_TYPE {
        return Err(DrawingProblem::NotFound(id));
    }
    let broken = |what: &str| DrawingProblem::Unavailable(format!("{id} is damaged: {what}"));
    let content = &object.content;
    let names: BTreeMap<String, String> = content
        .get("name")
        .and_then(|n| serde_json::from_value(n.clone()).ok())
        .ok_or_else(|| broken("its name"))?;
    let canvas = CanvasSize::read(
        text(content, "width").ok_or_else(|| broken("its width"))?,
        text(content, "height").ok_or_else(|| broken("its height"))?,
    )
    .map_err(|_| broken("its canvas"))?;
    let raws: Vec<RawShape> = content
        .get("shapes")
        .and_then(|s| serde_json::from_value(s.clone()).ok())
        .ok_or_else(|| broken("its shapes"))?;
    let kinds = ShapeKinds::standard(limits.clone());
    let shapes = raws
        .iter()
        .map(|r| kinds.build(r))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| broken("a shape"))?;
    Drawing::kept_at(
        id.clone(),
        DrawingName::from_languages(&names).map_err(|_| broken("its name"))?,
        canvas,
        shapes,
        limits,
        Revision::read(object.rev),
    )
    .map_err(|_| broken("its rules"))
}

/// The refusal for a failure of the store.
pub(crate) fn problem_of(why: &fs_objects::Error) -> DrawingProblem {
    match why {
        fs_objects::Error::NotFound(id) => {
            DrawingProblem::NotFound(DrawingId::read(&id.to_string()))
        }
        other => DrawingProblem::Unavailable(other.to_string()),
    }
}
