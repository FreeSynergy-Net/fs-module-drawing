//! The drawing service end to end: list, open with the shapes as rows, refusals, a bot at the door.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` over the memory store with the sample drawings, called over the socket like
//! a frontend.
#![cfg(unix)]

mod common;

use common::{all, field, invoke, me, page_with, serve, stranger};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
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

#[tokio::test(flavor = "current_thread")]
async fn the_four_sample_drawings_are_listed_without_any_command_on_a_row() {
    connected!(s, {
        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.total, Some(4));
        assert_eq!(list.may, ["drawing.create"]);
        let row = &list.rows[0];
        assert_eq!(row.0, HOUSE);
        assert_eq!(field(row, "name"), "House");
        assert_eq!(field(row, "shapes"), "4");
        assert_eq!(row.1, ["drawing.edit"]);
        assert_eq!(row.3, "1");
        let logo = &list.rows[3];
        assert_eq!(field(logo, "shapes"), "7");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn one_drawing_opens_with_its_size_and_its_shapes_as_rows() {
    connected!(s, {
        let open = page_with(s, RECORD, HOUSE, "", 0).await.unwrap();
        let house = &open.rows[0];
        assert_eq!(field(house, "name"), "House");
        assert_eq!(field(house, "size"), "200x160");
        assert_eq!(
            all(house, "shape"),
            [
                "rect house-body at 40,70 size 120x80 style fill.surface",
                "line house-roof-left from 30,70 to 100,20 style stroke.thick",
                "line house-roof-right from 100,20 to 170,70 style stroke.thick",
                "rect house-door at 88.5,100 size 24x50 style fill.accent",
            ]
        );
        let logo = page_with(s, RECORD, "drawing-logo", "", 0).await.unwrap();
        let shapes = all(&logo.rows[0], "shape");
        assert_eq!(shapes.len(), 7);
        assert!(shapes[0].starts_with("group logo-mark 3 shapes"));
        assert!(shapes[1].starts_with("ellipse logo-disc at 60,50 radii 40x40"));
        assert!(shapes[6].starts_with("text logo-name \"Sample\" at 30,112 font font.heading"));
    });
}

#[tokio::test(flavor = "current_thread")]
async fn unknown_calls_and_a_delete_are_refused() {
    connected!(s, {
        assert!(page_with(s, RECORD, "drawing-nobody", "", 0).await.is_err());
        let none = invoke(s, "drawing.get", "", &[("id", "drawing-nobody")], "").await;
        assert!(none.failed);
        assert_eq!(none.kind, "form-source-unknown-record");
        assert!(
            invoke(s, "drawing.delete", "", &[("id", HOUSE)], "")
                .await
                .failed
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        let first = page_with(s, ROWS, "all", "", 3).await.unwrap();
        assert_eq!(first.rows.len(), 3);
        assert_eq!(first.next, "3");
        let last = page_with(s, ROWS, "all", "3", 3).await.unwrap();
        assert_eq!(last.rows.len(), 1);
        assert_eq!(last.next, "");
        let count = invoke(s, "drawing.list", "", &[("limit", "3")], "").await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("drawing-list:3:more", "3")
        );
        let got = invoke(s, "drawing.get", "", &[("id", HOUSE)], "").await;
        assert_eq!(
            (got.text.as_str(), got.record.as_str()),
            ("drawing-found", HOUSE)
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_is_refused_at_the_door_and_another_person_is_refused_by_the_rules() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "drawing.get", HOUSE, &[], "").await;
            assert!(
                said.failed && said.kind == "form-source-forbidden",
                "{said:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "drawing.get", HOUSE, &[], "").await;
            assert!(said.failed, "{said:?}");
        })
        .await;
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
