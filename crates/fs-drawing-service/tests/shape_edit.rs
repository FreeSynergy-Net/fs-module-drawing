//! `drawing.shape.place.set` (move and resize in one) and `drawing.shape.remove` through the real door, with the refusals.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` called over the socket like the canvas editor.
#![cfg(unix)]

mod common;

use common::edits::{line_of, place, rejected, shapes};
use common::{invoke, me, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const HOUSE: &str = "drawing-house";
const LIGHT: &str = "drawing-traffic-light";
const LOGO: &str = "drawing-logo";
const FLOW: &str = "drawing-flowchart";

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
async fn a_rect_is_moved_without_a_change_of_size_and_resized_without_a_move() {
    connected!(s, {
        let (before, _) = shapes(s, HOUSE).await;
        let moved = place(s, HOUSE, "house-body", ["50", "60", "120", "80"], "1").await;
        assert!(!moved.failed && moved.text == "shape-placed", "{moved:?}");
        let (after, revision) = shapes(s, HOUSE).await;
        assert_eq!(revision, "2");
        assert!(
            line_of(s, HOUSE, "house-body")
                .await
                .contains("at 50,60 size 120x80")
        );
        let others = |v: &[String]| {
            v.iter()
                .filter(|l| !l.contains("house-body"))
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            others(&before),
            others(&after),
            "only that shape is written"
        );
        let resized = place(s, HOUSE, "house-body", ["50", "60", "60", "40"], "2").await;
        assert!(!resized.failed, "{resized:?}");
        assert!(
            line_of(s, HOUSE, "house-body")
                .await
                .contains("at 50,60 size 60x40")
        );
        let flat = place(s, HOUSE, "house-body", ["50", "60", "0", "40"], "3").await;
        assert!(
            rejected(&flat),
            "a rect needs an extent above zero: {flat:?}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_ellipse_takes_the_frame_as_its_box() {
    connected!(s, {
        let moved = place(s, LIGHT, "light-red", ["0", "0", "40", "40"], "1").await;
        assert!(!moved.failed, "{moved:?}");
        assert!(
            line_of(s, LIGHT, "light-red")
                .await
                .contains("at 20,20 radii 20x20")
        );
        let resized = place(s, LIGHT, "light-red", ["0", "0", "80", "40"], "2").await;
        assert!(!resized.failed, "{resized:?}");
        assert!(
            line_of(s, LIGHT, "light-red")
                .await
                .contains("at 40,20 radii 40x20")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_line_is_placed_by_the_box_of_its_start_and_end_and_scaled_about_it() {
    connected!(s, {
        // from 30,70 to 100,20: the box is 30,20 70x50
        let moved = place(s, HOUSE, "house-roof-left", ["0", "0", "70", "50"], "1").await;
        assert!(!moved.failed, "{moved:?}");
        assert!(
            line_of(s, HOUSE, "house-roof-left")
                .await
                .contains("from 0,50 to 70,0")
        );
        let resized = place(s, HOUSE, "house-roof-left", ["0", "0", "140", "100"], "2").await;
        assert!(!resized.failed, "{resized:?}");
        assert!(
            line_of(s, HOUSE, "house-roof-left")
                .await
                .contains("from 0,100 to 140,0")
        );
    });
}

const PATH: &str = "[[shape]]\nkind = \"path\"\nid = \"zig\"\nstyle = \"stroke.default\"\n";

#[tokio::test(flavor = "current_thread")]
async fn a_path_is_scaled_about_its_box_absolute_and_relative_alike() {
    connected!(s, {
        let abs = format!("{PATH}d = \"M 10 10 L 30 10 L 30 30\"\n");
        assert!(
            !invoke(s, "drawing.shape.add", HOUSE, &[("shapes", &abs)], "1")
                .await
                .failed
        );
        let moved = place(s, HOUSE, "zig", ["50", "50", "20", "20"], "2").await;
        assert!(!moved.failed, "{moved:?}");
        assert!(
            line_of(s, HOUSE, "zig")
                .await
                .contains("d M 50 50 L 70 50 L 70 70")
        );
        let resized = place(s, HOUSE, "zig", ["0", "0", "40", "40"], "3").await;
        assert!(!resized.failed, "{resized:?}");
        assert!(
            line_of(s, HOUSE, "zig")
                .await
                .contains("d M 0 0 L 40 0 L 40 40")
        );

        let rel = PATH.replace("zig", "rel") + "d = \"m 10 10 l 20 0 l 0 20\"\n";
        assert!(
            !invoke(s, "drawing.shape.add", HOUSE, &[("shapes", &rel)], "4")
                .await
                .failed
        );
        let both = place(s, HOUSE, "rel", ["100", "100", "40", "40"], "5").await;
        assert!(!both.failed, "{both:?}");
        assert!(
            line_of(s, HOUSE, "rel")
                .await
                .contains("d m 100 100 l 40 0 l 0 40")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_scale_that_would_be_rounded_is_refused_and_nothing_is_written() {
    connected!(s, {
        let thirds = format!("{PATH}d = \"M 0 0 L 1 0 L 3 3\"\n");
        assert!(
            !invoke(s, "drawing.shape.add", HOUSE, &[("shapes", &thirds)], "1")
                .await
                .failed
        );
        let said = place(s, HOUSE, "zig", ["0", "0", "1", "1"], "2").await;
        assert!(rejected(&said), "{said:?}");
        assert_eq!(shapes(s, HOUSE).await.1, "2");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_group_takes_everything_in_it_along() {
    connected!(s, {
        let (before, _) = shapes(s, LOGO).await;
        let said = place(s, LOGO, "logo-dots", ["0", "0", "72", "6"], "1").await;
        assert!(!said.failed, "{said:?}");
        let (after, _) = shapes(s, LOGO).await;
        assert_eq!(before.len(), after.len());
        assert!(
            line_of(s, LOGO, "logo-dot-left")
                .await
                .contains("at 6,3 radii 6x3")
        );
        assert!(
            line_of(s, LOGO, "logo-dot-right")
                .await
                .contains("at 66,3 radii 6x3")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_text_has_no_box_and_is_refused() {
    connected!(s, {
        let said = place(s, FLOW, "flow-start-label", ["0", "0", "10", "10"], "1").await;
        assert!(rejected(&said), "{said:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn place_is_refused_for_a_stale_revision_an_unknown_shape_and_a_frame_beyond_the_farthest_coordinate()
 {
    connected!(s, {
        let frame = ["1", "1", "10", "10"];
        assert!(!place(s, HOUSE, "house-door", frame, "1").await.failed);
        let stale = place(s, HOUSE, "house-door", frame, "1").await;
        assert!(
            stale.failed && stale.kind == "form-source-conflict",
            "{stale:?}"
        );
        let unknown = place(s, HOUSE, "nope", frame, "2").await;
        assert!(
            unknown.failed && unknown.kind == "form-source-unknown-record",
            "{unknown:?}"
        );
        let before = line_of(s, HOUSE, "house-door").await;
        for far in [
            ["2000000000000000", "1", "10", "10"],
            ["1", "-2000000000000000", "10", "10"],
            ["1", "1", "2000000000000000", "10"],
        ] {
            let said = place(s, HOUSE, "house-door", far, "2").await;
            assert!(rejected(&said), "{far:?}: {said:?}");
        }
        for bad in [["x", "1", "1", "1"], ["1", "1", "-1", "1"]] {
            assert!(place(s, HOUSE, "house-door", bad, "2").await.failed);
        }
        let unrevised = place(s, HOUSE, "house-door", frame, "").await;
        assert!(unrevised.failed, "{unrevised:?}");
        assert_eq!(line_of(s, HOUSE, "house-door").await, before);
        assert_eq!(shapes(s, HOUSE).await.1, "2", "nothing was written");
    });
}
