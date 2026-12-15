# Checklist: fs-module-drawing

Idea: module-drawing = the kind Drawing (a CreativeWork, vector-2d); a board is a collection of drawings; the core code MOVES in from the legacy program fs-draw.

These are the open items for this repo.

- [ ] MB-6: MOVE the core code of fs-draw (legacy repo /srv/FreeSynergy/fs-draw: crates fs-draw-core model, merge, geometry, spatial, svg, validate, repo) into this module (code and tests move, history named in the commits; fs-draw is re-made as a pure description). Not done in D1: slice D1 (2026-12-14) built the new kind and shape objects from the cut, without moving legacy code; the move must map the legacy model onto the `Shape` objects and keep the per-property merge.
- [x] licence files like the sibling repos (2026-12-14)

## Open after slice D1

- [ ] Editing: `drawing.create` / `drawing.edit` (with the expected revision) and merge per property (two people edit one drawing); D1 lists and opens only.
- [ ] Store over fs-objects (crate `fs-drawing-store`, a second implementation of the port `Drawings`, run by the conformance kit); the service runs on the memory store seeded with the samples until then.
- [ ] SVG import and export (`fs-format-svg`; ArtCraft adapter AC-2 as an UNPUBLISHED member inside this repo, behind our traits, cut CUT-artcraft-adapters).
- [ ] Thumbnails and a renderer (a shape list to pixels is not done here; the canvas draws).
- [ ] The canvas component (`fs-components-canvas`, WD4) that draws the shapes of a drawing; D1 shows the shapes as read-only rows only.
- [ ] Board references (W2): a drawing placed on a whiteboard by reference; connectors (WD2) are board objects and stay in the board module.
- [ ] Canvas size as a decimal field: the kind keeps `width` and `height` as exact text until the base types have a decimal field.
- [ ] Style names are checked for their form only; check them against the style layer once it exists (a missing style is a card for the style layer).
- [ ] Reader's language chain from the connection instead of the fixed `en` in the rows; the text of a `text` shape and the drawing name are text objects with all languages inside.
- [ ] Settings profile for the limits (max shapes, depth, path length) and the page size (both ship as data defaults now).
- [ ] Arc flags glued to the next number in path data (`a1 1 0 00.5.5`) are not read yet; path data is checked by commands and exact numbers.
- [ ] Remove the DEV-ONLY `[patch]` block of Cargo.toml and take registry versions once fs-kernel-types 0.1.12 (the base kinds) and the 0.7.0 line are tagged.
- [ ] First CI run on the branch head (fmt, clippy, tests, the windows job).

- [ ] MUST before the editing slice: replace the own SVG path parser and geometry (`path_data.rs`) by the geometry adapter (the craft-geom crate behind our `ShapeGeometry` trait, an unpublished member inside this repo; our exact-decimal check stays as the wrapper), and move the engine of the old drawing program fs-draw into this module (a move, not a rewrite) before paths typed by a person are parsed
- [ ] The draft `schema/whiteboard.capnp` (no consumers; own shapes and hex colours) is superseded by this module: retire it
- [ ] Fixed source id `drawing.sample` for `data/samples.toml` (as `recipe.sample`), so the program fs-draw points to the samples instead of owning a copy

- [ ] Shape kind `diamond`: the old whiteboard schema had it and this module does not (it has rect, ellipse, line, path, text, group); add it as a new shape object, or as data if the shape set becomes data
- [ ] Take what the old drawing engine needs from the media kinds contract once fs-kernel-types has them: the SVG export is a `vector-2d` media variant of a Drawing (a `Depiction` holding a `MediaRef`), never bytes or a path in the drawing itself

Prepared with the help of an AI assistant (Claude).
- [x] Drop the person DEV patch (fs-module-person 48b3f64e) in the workspace `Cargo.toml` at the person 0.7.0 tag (fs-person-service 0.7.0 served; tag from C2). (2026-12-15)
