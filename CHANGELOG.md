# Changelog

Version = tag.

## Unreleased

- Slice D1: the crate `fs-drawing-module` (kind `Drawing` extends `CreativeWork`; `DrawingName` as a text object, `CanvasSize`, shape objects behind the one trait `Shape`: rect, ellipse, line, path with checked `PathData`, text, group; exact decimal geometry, styles by name; the limits as data; port `Drawings` with `MemoryDrawings`; four sample drawings as TOML data; conformance kit behind the feature `conformance`) and the crate `fs-drawing-service` (forms rows and single-record, `drawing.list`, `drawing.get`, catalog, texts en and de). Development patch to fs-kernel-types main 8f25e487, interfaces 2d2ee119, rpc cd78f154. Written with the help of Claude Sonnet 5.5 (Anthropic).
