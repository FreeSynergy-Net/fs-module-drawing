//! `drawing.shape.frame` (a shape drawn by a drag) through the real door, with the refusals and the declared kinds.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` called over the socket like the canvas frame tool.
#![cfg(unix)]

mod common;

use std::collections::BTreeSet;

use common::edits::{frame, line_of, place, rejected, shapes};
use common::{me, serve, stranger};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const HOUSE: &str = "drawing-house";

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn a_box_gives_the_same_shape_in_all_four_drag_directions() {
    connected!(s, {
        let drags = [
            ["10", "20", "50", "60"],
            ["50", "60", "10", "20"],
            ["50", "20", "10", "60"],
            ["10", "60", "50", "20"],
        ];
        for (revision, [x1, y1, x2, y2]) in (1..).zip(drags) {
            let said = frame(
                s,
                HOUSE,
                ["rect", "box", x1, y1, x2, y2],
                &revision.to_string(),
            )
            .await;
            assert!(!said.failed, "{said:?}");
            assert_eq!(said.text, format!("shape-framed:drawn-{revision}"));
            assert_eq!(said.record, HOUSE);
            let line = line_of(s, HOUSE, &format!("drawn-{revision}")).await;
            assert!(
                line.contains("at 10,20 size 40x40 style fill.surface"),
                "{line}"
            );
        }
        let ellipse = frame(s, HOUSE, ["ellipse", "box", "10", "10", "0", "0"], "5").await;
        assert!(!ellipse.failed, "{ellipse:?}");
        let round = line_of(s, HOUSE, "drawn-5").await;
        assert!(round.contains("at 5,5 radii 5x5"), "{round}");
        let diamond = frame(s, HOUSE, ["diamond", "box", "0", "0", "8", "4"], "6").await;
        assert!(!diamond.failed, "{diamond:?}");
        assert!(
            line_of(s, HOUSE, "drawn-6")
                .await
                .contains("at 0,0 size 8x4")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_line_runs_from_the_first_point_to_the_second() {
    connected!(s, {
        let said = frame(s, HOUSE, ["line", "segment", "30", "5", "10", "1.5"], "1").await;
        assert!(!said.failed, "{said:?}");
        let line = line_of(s, HOUSE, "drawn-1").await;
        assert!(
            line.contains("from 30,5 to 10,1.5 style stroke.default"),
            "{line}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn flat_boxes_zero_lines_and_mismatched_rules_are_refused_and_nothing_is_written() {
    connected!(s, {
        for drag in [
            ["rect", "box", "1", "1", "1", "9"],
            ["rect", "box", "1", "1", "9", "1"],
            ["ellipse", "box", "3", "3", "3", "3"],
            ["line", "segment", "4", "4", "4", "4"],
            ["rect", "segment", "1", "1", "9", "9"],
            ["line", "box", "1", "1", "9", "9"],
            ["rect", "circle", "1", "1", "9", "9"],
            ["group", "box", "1", "1", "9", "9"],
            ["text", "box", "1", "1", "9", "9"],
            ["path", "segment", "1", "1", "9", "9"],
            ["star", "box", "1", "1", "9", "9"],
            ["rect", "box", "x", "1", "9", "9"],
            ["rect", "box", "1", "1", "9", ""],
            ["rect", "box", "2000000000000000", "1", "9", "9"],
        ] {
            let said = frame(s, HOUSE, drag, "1").await;
            assert!(rejected(&said), "{drag:?}: {said:?}");
        }
        assert_eq!(shapes(s, HOUSE).await.1, "1", "nothing was written");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stale_revision_an_unknown_drawing_and_a_missing_revision_are_refused() {
    connected!(s, {
        let drag = ["rect", "box", "1", "1", "9", "9"];
        assert!(!frame(s, HOUSE, drag, "1").await.failed);
        let stale = frame(s, HOUSE, drag, "1").await;
        assert!(
            stale.failed && stale.kind == "form-source-conflict",
            "{stale:?}"
        );
        let unknown = frame(s, "drawing-nope", drag, "1").await;
        assert!(
            unknown.failed && unknown.kind == "form-source-unknown-record",
            "{unknown:?}"
        );
        let unrevised = frame(s, HOUSE, drag, "").await;
        assert!(unrevised.failed, "{unrevised:?}");
        assert_eq!(shapes(s, HOUSE).await.1, "2", "only the first was written");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_new_shape_can_be_placed_afterwards_and_the_old_ones_stay() {
    connected!(s, {
        let (before, _) = shapes(s, HOUSE).await;
        assert!(
            !frame(s, HOUSE, ["rect", "box", "0", "0", "10", "10"], "1")
                .await
                .failed
        );
        let moved = place(s, HOUSE, "drawn-1", ["5", "5", "10", "10"], "2").await;
        assert!(!moved.failed, "{moved:?}");
        assert!(
            line_of(s, HOUSE, "drawn-1")
                .await
                .contains("at 5,5 size 10x10")
        );
        let (after, _) = shapes(s, HOUSE).await;
        assert_eq!(after.len(), before.len() + 1);
        assert_eq!(&after[..before.len()], &before[..]);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stranger_may_not_draw() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = frame(&c.client, HOUSE, ["rect", "box", "1", "1", "9", "9"], "1").await;
            assert!(
                said.failed && said.kind == "form-source-forbidden",
                "{said:?}"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_form_frame_kinds_lists_exactly_the_kinds_the_command_accepts() {
    connected!(s, {
        let page = common::page_with(s, "frame-kinds@1.0.0", "", "", 0)
            .await
            .unwrap();
        let listed: BTreeSet<(String, String, String)> = page
            .rows
            .iter()
            .map(|r| {
                (
                    common::field(r, "kind").to_owned(),
                    common::field(r, "frame-kind-rule").to_owned(),
                    common::field(r, "frame-kind-icon").to_owned(),
                )
            })
            .collect();
        let want = [
            ("rect", "box", "draw-rectangle"),
            ("ellipse", "box", "draw-ellipse"),
            ("diamond", "box", "draw-polygon"),
            ("line", "segment", "draw-line"),
        ]
        .map(|(k, r, i)| (k.to_owned(), r.to_owned(), i.to_owned()));
        assert_eq!(listed, want.clone().into());
        assert_eq!(page.total, Some(4));
        // every listed kind is accepted by the command with its own rule; the others are not
        let mut revision = 1;
        for (kind, rule, _) in &want {
            let said = frame(
                s,
                HOUSE,
                [kind, rule, "1", "1", "9", "8"],
                &revision.to_string(),
            )
            .await;
            assert!(!said.failed, "{kind}: {said:?}");
            revision += 1;
        }
        for kind in ["group", "text", "path"] {
            let said = frame(
                s,
                HOUSE,
                [kind, "box", "1", "1", "9", "8"],
                &revision.to_string(),
            )
            .await;
            assert!(rejected(&said), "{kind}: {said:?}");
        }
    });
}
