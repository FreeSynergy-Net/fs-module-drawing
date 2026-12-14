//! The kind `Drawing` as a description of fs-kernel-types.
//!
//! Pattern: Builder (a `KindSheet` resolved against the published base kinds) - `Drawing` extends `CreativeWork` (so it has its name,
//! description, language and licence) and adds only what a drawing is: the size of its canvas. The shapes are parts of the drawing
//! (objects behind the trait `Shape`), not fields of the kind.

use fs_kernel_types::{
    BaseKinds, BasicType, CheckedName as _, DescriptionProblem, FieldDescription, KindName,
    KindSheet, TypeDescription, TypeRegistry,
};

/// The standard the kind is mapped to (schema.org `ImageObject` is the nearest; SVG 2 is the exchange format, not the stored truth).
pub const DRAWING_STANDARD: &str = "https://schema.org/ImageObject";

/// The kind `Drawing`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingKind;

impl DrawingKind {
    /// The name of the kind.
    ///
    /// # Panics
    /// Never: `Drawing` is a valid kind name.
    #[must_use]
    pub fn name() -> KindName {
        KindName::parse("Drawing").expect("`Drawing` is a valid kind name")
    }

    /// The kind it extends.
    #[must_use]
    pub fn parent() -> KindName {
        KindName::creative_work()
    }

    /// The sheet: the own fields only, with the parent named. The canvas size is an exact decimal kept as text until the base
    /// types have a decimal field (a card in CHECKLIST.md).
    ///
    /// # Errors
    /// What the description refuses (never for this sheet).
    pub fn sheet() -> Result<KindSheet, DescriptionProblem> {
        let own = TypeDescription::new("Drawing", "drawing", DRAWING_STANDARD, "drawing")
            .field(
                FieldDescription::new("width", BasicType::Text)
                    .required()
                    .label("drawing.width"),
            )
            .field(
                FieldDescription::new("height", BasicType::Text)
                    .required()
                    .label("drawing.height"),
            );
        Ok(KindSheet::new(own)?.extends(Self::parent()))
    }

    /// The kind resolved against the base kinds (fields of `Object` and `CreativeWork` first, then its own).
    ///
    /// # Errors
    /// What the resolving refuses (never for this sheet).
    pub fn registry() -> Result<TypeRegistry, DescriptionProblem> {
        let mut registry = TypeRegistry::new();
        registry.resolve(vec![Self::sheet()?], &BaseKinds)?;
        Ok(registry)
    }
}
