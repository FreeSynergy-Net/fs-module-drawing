# Checklist: fs-module-drawing

Idea: module-drawing = the kind Drawing (a CreativeWork, vector-2d); a board is a collection of drawings; the core code MOVES in from the legacy program fs-draw.

These are the open items for this repo.

- [ ] MB-6: MOVE the core code of fs-draw (legacy repo /srv/FreeSynergy/fs-draw, tag v0.0.2 = c4ec0c13; main fe521c79 has the same core) into this module. STAGE 1 is on branch `unreviewed/mb6-core-move` (rules, diamond, fs-drawing-geometry, fs-drawing-store, create/edit); open until it has landed, the cards below are stage 1 leftovers and stage 2. fs-draw is re-made as a pure description after stage 2.
- [x] licence files like the sibling repos (2026-12-14)

## Open after slice D1

- [x] Per-shape editing (D3, 2026-12-15, branch `unreviewed/d3-shape-edit`): `drawing.shape.place.set` (one shape at a whole frame x/y/width/height: move and resize in one command, a path or line is scaled about its box, a group takes its children along) and `drawing.shape.remove` (a group goes with its children), both with the expected revision and the whole drawing re-admitted; open: the box of a path with curves comes from the f64 engine, so a resize of it may be refused as inexact (card below)
- [x] `drawing.shape.frame` (D4, 2026-12-16): a new shape drawn by a drag (kind, rule box|segment, two exact points, expected revision); the kinds come from the registry (`ShapeKinds::drawable`: rule and icon name are data of the kinds) and are served as the form `frame-kinds@1.0.0` (one record per kind: `kind`, `rule`, `icon`)
- [ ] Add the form `frame-kinds@1.0.0` to the form catalog of the contract (fs-kernel-interfaces `data/forms.txt`, owner c3): this module serves it already, the contract test and the conformance kit only know the forms of that file.
- [ ] Forms binding of the frame tool in fs-draw (description repo, c6): the form action `create` -> `drawing.shape.frame` with the arguments kind, rule, x1, y1, x2, y2.
- [ ] `drawing.shape.order` (z-order: front, back, forward, backward of one shape) as the next per-shape command, then align and distribute over several shapes
- [ ] A path with curves or arcs has a box found by the f64 engine, so resizing it can be refused as "no exact decimal"; give `PathData` an exact box (control points hull for lines, exact extremes for curves) or accept the hull
- [x] Editing: `drawing.create` / `drawing.edit` (with the expected revision) (2026-12-14, MB-6 stage 1; on the branch until it lands). Merge per property is the next card.
- [x] Store over fs-objects (crate `fs-drawing-store`, a second implementation of the port `Drawings`, run by the kit rows that start from `create`) (2026-12-14, MB-6 stage 1).
- [ ] SVG import and export (`fs-format-svg`; ArtCraft adapter AC-2 as an UNPUBLISHED member inside this repo, behind our traits, cut CUT-artcraft-adapters).
- [ ] Thumbnails and a renderer (a shape list to pixels is not done here; the canvas draws).
- [ ] The canvas component (`fs-components-canvas`, WD4) that draws the shapes of a drawing; D1 shows the shapes as read-only rows only.
- [ ] Board references (W2): a drawing placed on a whiteboard by reference; connectors (WD2) are board objects and stay in the board module.
- [ ] Canvas size as a decimal field: the kind keeps `width` and `height` as exact text until the base types have a decimal field.
- [ ] Style names are checked for their form only; check them against the style layer once it exists (a missing style is a card for the style layer).
- [ ] Reader's language chain from the connection instead of the fixed `en` in the rows; the text of a `text` shape and the drawing name are text objects with all languages inside.
- [ ] Settings profile for the limits (max shapes, depth, path length) and the page size (both ship as data defaults now).
- [x] Arc flags glued to the next number in path data (`a1 1 0 00.5.5`) are read as single characters by the own `path_data.rs` too (2026-12-14, AC-2 branch `unreviewed/ac2-format-svg`; the own parser stays until the swap card below is done).
- [x] Remove the DEV-ONLY `[patch]` block of Cargo.toml and take registry versions once fs-kernel-types 0.1.12 (the base kinds) and the 0.7.0 line are tagged. (2026-12-15, branch `unreviewed/pin-rpc-070`; no `[patch]` and no git source in the published crates remain)
- [ ] Release caller (`.github/workflows/release.yml`, Windows build and smoke test), `metainfo.xml`, `catalog/settings.toml`: the module package (0.0.2 card; written 2026-12-16 on branch `unreviewed/release-caller`, tick when landed and the first release run is green)
- [ ] First CI run on the branch head (fmt, clippy, tests, the windows job).

- [ ] MUST before the editing slice: replace the own SVG path parser and geometry (`path_data.rs`) by the geometry adapter (the craft-geom crate behind our `ShapeGeometry` trait, an unpublished member inside this repo; our exact-decimal check stays as the wrapper), and move the engine of the old drawing program fs-draw into this module (a move, not a rewrite) before paths typed by a person are parsed
- [ ] The draft `schema/whiteboard.capnp` (no consumers; own shapes and hex colours) is superseded by this module: retire it
- [ ] Fixed source id `drawing.sample` for `data/samples.toml` (as `recipe.sample`), so the program fs-draw points to the samples instead of owning a copy

- [x] (2026-12-14, MB-6 stage 1) Shape kind `diamond`: the old whiteboard schema had it and this module does not (it has rect, ellipse, line, path, text, group); add it as a new shape object, or as data if the shape set becomes data
- [ ] Take what the old drawing engine needs from the media kinds contract once fs-kernel-types has them: the SVG export is a `vector-2d` media variant of a Drawing (a `Depiction` holding a `MediaRef`), never bytes or a path in the drawing itself

## MB-6 stage 1 leftovers and stage 2 (cards, 2026-12-14)

- [x] The service still runs on the memory store: compose it over `ObjectDrawings` (a database path in the service start, the owner as `By`), then the sample drawings are imported once into the store; the kit seed (fixed ids) needs a variant for stores that make their own ids. (2026-12-15, branch `unreviewed/d2-store-io`; `objects.db` in the data folder, samples imported once into an EMPTY store through the port with store-made ids; open: the kit seed variant, and a fixed source id for the samples)
- [ ] K1 rest: the own SVG path parser and checks in `path_data.rs` move into the adapter (`fs-drawing-geometry` reads the outline with kurbo `BezPath::from_svg` already); and the DEV-ONLY rev of craft-geom (`091f0173`, unpublished adapter, `publish = false`) is bumped by the foreign-pin-bump workflow step; the Windows build of the adapter is not tried yet (no Windows target on the build machine): the `windows` CI job must show it.
- [ ] Newer heads exist than the pins of this repo (fs-kernel-interfaces next/0.7.0 efbf385b, fs-kernel-rpc next/0.7.0 af3f8d47, fs-kernel-types main 8f25e487 is current): take them together with the sibling repos in one step.
- [ ] Merge reference: the legacy per-property merge, the unit clocks (`merge/`, `doc/`, `clock.rs`) stay in fs-draw ONLY as a reference for test cases; live concurrent editing is Loro + iroh behind a trait (decided, artcraft-gap-table), until then one writer with `expect`. `order.rs` is not moved: element order is fs-lib-rank.
- [ ] Board (card for fs-module-board): the legacy Board/Page/Connector/Anchor model and the page and cycle rules of `reading/` belong to the board module. The legacy Anchor becomes a field or extension of the EXISTING board connector (no second connector object); the geometry of the arrow stays in drawing; pages are a new board concept, decided there.
- [x] Stage 2: SVG import and export as the format kind `fs-format-svg` (AC-2): the crate (reader with hostile fixtures, writer, round trip, conformance kit) as an unpublished member (2026-12-14, branch `unreviewed/ac2-format-svg`). Open: the service wiring (card below).
- [ ] Stage 2: media kinds (Depiction, MediaRef, `vector-2d` export) after fs-kernel-types 0.1.13.
- [ ] Inside `fs-drawing-geometry` numbers are f64 (craft-geom, the rstar index): they never cross the crate edge, but a hit or a box is only as exact as f64 (the result is turned back to the shortest exact decimal). Check once whether an exact engine is needed for very large coordinates (limit today +-1e15).
- [ ] Not moved from the legacy geometry: align and distribute (editor commands of the D2 slice, as moves with exact numbers), rotation (a shape has no angle here); the legacy editor commands `repo/editor/*` (add, props, transform, tree, undo, copy) are the list of what D2 needs, rebuilt over the Shape objects, not moved.
- [ ] Hit and box of a `text` shape need font metrics (the style layer); today a text has no box and is never hit.
- [ ] The own JSON format of fs-draw (`format/`) is DROPPED (storage is AS2); there is no import of old boards; the legacy program stays usable for whoever has them.
- [x] The numbers of a `path` are checked: `drawing.create` and `drawing.edit` let the engine read every outline (kurbo, `DrawingLimits::admit_geometry`) and refuse a box beyond the farthest coordinate, or an outline the engine cannot read, before any write (2026-12-14, MB-6 fix M1). Open: the same check inside the stores (a caller of the port other than the service), because the engine is an unpublished crate the stores do not depend on.
- [ ] The name of a drawing is written in `en` by `drawing.create/edit` until the reader's language chain comes from the connection; an edit of the name replaces all languages.

- [ ] Windows build of the geometry adapter (the crate `fs-drawing-geometry` with the git dependency craft-geom): not tried on a Windows target yet; the `windows` check job must show it green before any release (a red Windows job is fixed, never switched off)
- [ ] Supply-chain allow line for the git source of craft-geom (storytold/craft-libs, exact revision 091f0173), reviewed once in the source gate, with the notice and attribution files shipped in the package
- [x] 2026-12-16 (T3): the file `LICENSE-THIRD-PARTY-craft-libs` (notice, revision, licence text) sits in the repo root, so the packaging step `copy_docs` (LICENSE* next to the binaries) ships it with the package; the Apache text stays referenced, not copied. Note: craft-svg is a git dependency too; its allow line belongs to the same card above.
- [ ] Bump the craft-geom revision through the foreign-pin-bump workflow in a short rhythm (follow upstream, never patch their code); a red adapter kit is an adapter fix
- [ ] The legacy tests of the old drawing program that stay behind are accounted for per area in a drop list (where each responsibility lives now or which card holds it); the legacy code is not deleted before each area has a home or an accepted drop

## AC-2 `fs-format-svg` cards (2026-12-14)

- [x] Service wiring: `drawing.import` / `drawing.export` commands behind the door; the module declares `drawing.create` and `drawing.shape.add` for import (the words in `crates/fs-format-svg/data/import.toml`) and hands `Node` trees of the shape objects (field names of `RawShape`) to the writer. (2026-12-15, branch `unreviewed/d2-store-io`; `drawing.shape.add` is a real command too (top level, with `expect`); the import checks the reading against the declaration and then makes the drawing in ONE `create`; export returns the SVG in the answer text; open: the left-out list is only counted in the answer, a shape added into a group, SVG as a blob field)
- [ ] SVGZ with an inflate-ratio bound (craft-svg `svgz::inflate` bounds output bytes only, not the ratio); plain `.svg` only in version 1.
- [ ] Upstream issue (craft-libs, from the user's profile): make the limits of `paths::import` caller-passable (its constants are fixed; `fs-format-svg` runs the public preflight with our limits and does not call `paths::import`, which flattens every shape to a Bezier path in millimetres, skips text and refuses a file holding a script).
- [ ] Style creation by import is a command of the style layer (new style entries carrying the colour value); until then an unknown paint becomes the default style and is told in `left_out`; the table of paints is data (`crates/fs-format-svg/data/colours.toml`).
- [ ] `craft-svg` (and with it `fs-format-svg`) moves to its own repo when craft-svg is published on a registry.
- [ ] Text with `tspan` and rounded corners (`rx`, `ry`) of a rect; `use` with an internal `#id` (instantiated within the element and nesting limits); `transform` (today the element is left out); inheritance of more than fill, stroke and stroke width.
- [ ] Absolute units: done (px, in, pc exact; mm, cm, pt exact rationals rounded at 28 digits). Percent, em, ex stay left out (they need a context).
- [ ] Swap the own `path_data.rs` for craft-svg's path grammar behind our trait in the module itself (the import already uses craft's grammar and the own parser only checks what comes out); then delete `path_data.rs` (the compact arc flag is fixed in it meanwhile).
- [ ] `fs-format-svg/src/numbers.rs` repeats the f64 to decimal rule of `fs-drawing-geometry/src/edge.rs`: one shared small crate or a public function of the adapter.
- [ ] Cargo-deny source line for the craft-libs git source in `fs-tool-release` configs/deny.toml (landing separately); Windows job must show `fs-format-svg` green.

- [ ] Before the first tag that ships the SVG import (not 0.0.1: the service does not use `fs-format-svg` yet): the bounds of the SVG import (`data/limits.toml` of fs-format-svg) are a security bound without floors in code: add tighten-only floors, as the relay profile of the broadcast module has
- [ ] Before the first tag of the drawing module: one path grammar for the edit commands and the import (craft's parser behind our trait), the own `path_data.rs` out of the path typed by a person (2026-12-15: the own parser now has bounds as data with code floors for length, commands and points, and hostile-input tests; left: the swap itself, as V1 card above)
- [ ] Export of person text with characters that are invalid in XML (control characters U+0000 to U+001F except tab, line feed and carriage return) gives an unreadable file: refuse or drop them with a left-out note, and add a test row
- [ ] Before V1: full review of the SVG import with mutants (parser adapter on hostile input)
- [ ] FULL review and mutation tests before V1 (whole module, store and service; security finished state, CLAUDE.md section 4 hard limit 2)

Prepared with the help of an AI assistant (Claude).
- [x] Drop the person DEV patch (fs-module-person 48b3f64e) in the workspace `Cargo.toml` at the person 0.7.0 tag (fs-person-service 0.7.0 served; tag from C2). (2026-12-15)

## Cards from the review of d2-store-io (15.12.2026)

- [x] TAG GATE (owner: c6): tighten-only code floors for the `fs-format-svg` limits plus a hostile test, before the tag that ships SVG import. (2026-12-16: every limit of `data/limits.toml` has a code floor in `limits.rs`, a wider value is refused when read, as `PathBounds`; table of tests in `tests/floors.rs`; review b9 K1/N1: `SvgLimits` and `DrawingLimits` have no public `Deserialize` and no public fields, text reaches them only through `read`, compile_fail doc-tests keep it so)
- [ ] N1: `drawing.export` hands its SVG over as a blob once `ModuleRead::blob` works; today the whole text sits in the answer text.
- [ ] N2: a typed import answer that carries the left-out list, instead of the string `drawing-imported:<n>-left-out`.
- [ ] N3: the refusal detail of the import uses a Debug print of a value; give it its code instead.
- [ ] N4: the sample drawings come back after a person deleted everything; keep a "seeded" mark so they are imported once only.
- [ ] N5: the imported drawing's name is the default `Imported drawing` in `en`; the name language card above covers it.

## Cards from the review of d3-shape-edit (15.12.2026)

- [ ] N1: removing the last member of a group leaves an empty group (no frame, so it can never be placed): refuse the removal or remove the empty group too, as ONE rule in the group object.
- [ ] N2: unit rows for `Remap` and `mapped` (a relative move after the first pair, horizontal and vertical lines, compact arc flags, a turned arc with an unequal scale).
- [ ] N3: the command doc of `drawing.shape.place.set` says that the box of a path or text comes from the engine and may be refused as not exact.

## Cards from the review of d4-shape-frame (16.12.2026)

- [x] 2026-12-16 N1: `Stroke` and `Drawable` carry the shape kind, `FrameRule` and `IconName` (branch d4-shape-frame-b, a077c952).
- [x] 2026-12-16 N2: the icon is an `Option<IconName>`; a bad name refuses the load (d4-shape-frame-b).
- [x] 2026-12-16 N3: `frame-kinds@1.0.0` goes into the contract's form list (owner c3, next interfaces release, with named channels items/label/rule/icon); then drop the `AHEAD_OF_THE_CONTRACT` skip in `tests/catalog.rs` and change the map to the named channels.
- [ ] N4: check the icon names against fs-icons (is the diamond `draw-polygon`?).
- [ ] N5: the command help repeats the kind list: point to the form `frame-kinds` instead.
- [ ] From the earlier rows: `SvgLimits::read` returns a typed error (b9 N1 of the floors review); floors for the other `DrawingLimits` fields before V1 (N2); every package ships the licences of all its Rust dependencies as one generated file (N3, owner: tool, c5).
- [ ] N6: `IconName` exists three times (fs-components-styles icon_name.rs, the canvas' local copy, this module's): one `IconName` in fs-kernel-types, and the three become uses of it (card at c3 and the owners); until then the module's copy stays.
- [ ] Store test: one damaged drawing object is answered `Unavailable` and does not stop the others
