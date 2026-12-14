# fs-module-drawing

The drawing module: a drawing is a kind of creative work stored as vector graphics (SVG as the format); a board is a collection of drawings. The core code of the old program fs-draw moves here.

## Status

Working version, only lightly tested, may change. The first slice D1 (read-only) is built on a development branch:

- `fs-drawing-module`: the kind `Drawing` (extends `CreativeWork`), shape objects behind ONE trait `Shape` (rect, ellipse, line, path, text, group) with exact decimal geometry and styles by NAME, the port `Drawings` (list, get) with a memory store, four sample drawings and the rules (limits) as data, and a conformance kit.
- `fs-drawing-service`: the module as a service (forms `rows` and `single-record`, commands `drawing.list` and `drawing.get`, owner only).

Not built yet: editing, SVG import and export, the engine of the old program fs-draw, thumbnails and the canvas (see CHECKLIST.md). The program fs-draw becomes a description over this module.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
