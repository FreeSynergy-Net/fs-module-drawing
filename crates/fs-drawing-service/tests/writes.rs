//! The drawing service end to end: create and edit with the revision, refusals before any write.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` over the memory store with the sample drawings, called over the socket like
//! a frontend.
#![cfg(unix)]

mod common;

use common::{all, field, invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";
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

const TWO_SHAPES: &str = "[[shape]]\nkind = \"rect\"\nid = \"a\"\nstyle = \"stroke.default\"\nx = \"0\"\ny = \"0\"\nwidth = \"10\"\nheight = \"5\"\n\n[[shape]]\nkind = \"diamond\"\nid = \"b\"\nstyle = \"stroke.default\"\nx = \"2\"\ny = \"2\"\nwidth = \"6\"\nheight = \"6\"\n";

#[tokio::test(flavor = "current_thread")]
async fn a_drawing_is_made_opened_and_edited_with_its_revision() {
    connected!(s, {
        let made = invoke(
            s,
            "drawing.create",
            "",
            &[
                ("name", "Boxes"),
                ("width", "100"),
                ("height", "80"),
                ("shapes", TWO_SHAPES),
            ],
            "",
        )
        .await;
        assert!(!made.failed, "{made:?}");
        assert_eq!(made.text, "drawing-created");
        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        let row = &open.rows[0];
        assert_eq!(field(row, "name"), "Boxes");
        assert_eq!(field(row, "size"), "100x80");
        assert_eq!(all(row, "shape").len(), 2);
        assert!(all(row, "shape")[1].starts_with("diamond b"));
        assert_eq!(row.3, "1");
        let edited = invoke(s, "drawing.edit", &made.record, &[("name", "Renamed")], "1").await;
        assert!(!edited.failed, "{edited:?}");
        let again = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&again.rows[0], "name"), "Renamed");
        assert_eq!(again.rows[0].3, "2");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stale_edit_is_a_conflict_and_a_missing_revision_is_refused() {
    connected!(s, {
        let ok = invoke(s, "drawing.edit", HOUSE, &[("name", "A")], "1").await;
        assert!(!ok.failed, "{ok:?}");
        let stale = invoke(s, "drawing.edit", HOUSE, &[("name", "B")], "1").await;
        assert!(stale.failed);
        assert_eq!(stale.kind, "form-source-conflict");
        let none = invoke(s, "drawing.edit", HOUSE, &[("name", "C")], "").await;
        assert!(none.failed);
        let nothing = invoke(s, "drawing.edit", HOUSE, &[], "2").await;
        assert!(nothing.failed, "an edit that names nothing is refused");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn bad_input_is_refused_and_nothing_is_made() {
    connected!(s, {
        let cases: [(&str, &str, &str, &str); 4] = [
            ("  ", "10", "10", ""),
            ("Flat", "0", "10", ""),
            (
                "Far",
                "10",
                "10",
                "[[shape]]\nkind = \"rect\"\nid = \"a\"\nstyle = \"stroke.default\"\nx = \"2000000000000000\"\ny = \"0\"\nwidth = \"1\"\nheight = \"1\"\n",
            ),
            (
                "Twice",
                "10",
                "10",
                "[[shape]]\nkind = \"nope\"\nid = \"a\"\n",
            ),
        ];
        for (name, width, height, shapes) in cases {
            let said = invoke(
                s,
                "drawing.create",
                "",
                &[
                    ("name", name),
                    ("width", width),
                    ("height", height),
                    ("shapes", shapes),
                ],
                "",
            )
            .await;
            assert!(
                said.failed && said.kind == "form-source-rejected",
                "{name}: {said:?}"
            );
        }
        assert_eq!(
            page_with(s, ROWS, "all", "", 0).await.unwrap().total,
            Some(4)
        );
    });
}

fn one_path(data: &str) -> String {
    format!("[[shape]]\nkind = \"path\"\nid = \"p\"\nstyle = \"stroke.default\"\nd = \"{data}\"\n")
}

#[tokio::test(flavor = "current_thread")]
async fn a_path_beyond_the_farthest_coordinate_or_a_malformed_one_is_refused_before_any_write() {
    connected!(s, {
        let far = one_path("M 0 0 L 2000000000000000 5");
        let curved = one_path("M 0 0 C 1 1 2 2 -1000000000000001 5");
        let broken = one_path("M 0 0 L x y");
        let exponent = one_path("M 0 0 L 1e400 5");
        for (what, shapes) in [
            ("far", far),
            ("curved", curved),
            ("broken", broken),
            ("exponent", exponent),
        ] {
            let said = invoke(
                s,
                "drawing.create",
                "",
                &[
                    ("name", "P"),
                    ("width", "10"),
                    ("height", "10"),
                    ("shapes", &shapes),
                ],
                "",
            )
            .await;
            assert!(
                said.failed && said.kind == "form-source-rejected",
                "{what}: {said:?}"
            );
        }
        // the same on an edit: the drawing stays at its revision
        let edit = invoke(
            s,
            "drawing.edit",
            HOUSE,
            &[("shapes", &one_path("M 0 0 L 2000000000000000 5"))],
            "1",
        )
        .await;
        assert!(
            edit.failed && edit.kind == "form-source-rejected",
            "{edit:?}"
        );
        let still = page_with(s, RECORD, HOUSE, "", 0).await.unwrap();
        assert_eq!(still.rows[0].3, "1");
        // a path inside the limit is taken
        let fine = invoke(
            s,
            "drawing.create",
            "",
            &[
                ("name", "P"),
                ("width", "10"),
                ("height", "10"),
                ("shapes", &one_path("M 0 0 L 5 5")),
            ],
            "",
        )
        .await;
        assert!(!fine.failed, "{fine:?}");
    });
}
