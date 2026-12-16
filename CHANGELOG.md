# Changelog

Version = tag.

## Unreleased

## 0.0.2 - 16.12.2026

This tag ships the module package (release caller, Windows x86_64) and the first editing commands.

Working version, only lightly tested, may change.

- Module package pieces: the release caller (`release.yml`, kind module, name `drawing`, service `fs-drawing-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).
- SVG import limits (`fs-format-svg`) have code floors: a settings profile may be stricter, a wider value is refused when read; hostile-input tests. Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates only; the program package of the service comes with the release caller (card, 0.0.2).
SVG import is not in 0.0.1: the service does not use fs-format-svg yet; the module and store are published, the service is not published here (see below).

- Per-shape editing: `drawing.shape.place.set` (one shape at the frame x, y, width, height at the revision the caller saw; the same size is a move, another size a resize; a line is placed by the box of its start and end, a line or path is scaled about its box, a group takes its children along; a scale that would be rounded is refused) and `drawing.shape.remove` (a group goes with its children); the shape objects carry `frame` and `mapped` (the trait `Shape`), the whole drawing is checked again before the one write; new refusals `ShapeNotFound`, `ShapeUnplaceable`, `FrameFlat`, `NotExact`. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Path data bounds (tag gate: one path grammar): `PathBounds` carries the longest path, the most commands and the most points as data (`max_path_length`, `max_path_commands`, `max_path_points` in `data/limits.toml`), each under a code floor no profile may raise (65536 characters, 16384 commands, 32768 points; stricter allowed, weaker refused as `LimitAboveFloor`); `PathData::parse` takes the bounds object and stops at the first overrun; hostile-input and mutant-guard tests. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Pin-only wave to fs-kernel-rpc 0.7.0: fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, fs-kernel-types 0.1.13, rust-version 1.95; the rpc, interfaces and types dev patches are dropped (served); fs-person-service 0.7.0 comes from the registry, no patch and no git source remain. No code change was needed. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1: the crate `fs-drawing-module` (kind `Drawing` extends `CreativeWork`; `DrawingName` as a text object, `CanvasSize`, shape objects behind the one trait `Shape`: rect, ellipse, line, path with checked `PathData`, text, group; exact decimal geometry, styles by name; the limits as data; port `Drawings` with `MemoryDrawings`; four sample drawings as TOML data; conformance kit behind the feature `conformance`) and the crate `fs-drawing-service` (forms rows and single-record, `drawing.list`, `drawing.get`, catalog, texts en and de). Development patch to fs-kernel-types main 8f25e487, interfaces 2d2ee119, rpc cd78f154. Written with the help of Claude Sonnet 5.5 (Anthropic).
