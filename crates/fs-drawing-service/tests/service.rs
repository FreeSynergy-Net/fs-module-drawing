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
        assert_eq!(list.may.len(), 0);
        let row = &list.rows[0];
        assert_eq!(row.0, HOUSE);
        assert_eq!(field(row, "name"), "House");
        assert_eq!(field(row, "shapes"), "4");
        assert_eq!(row.1.len(), 0);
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
async fn unknown_and_changing_calls_are_refused() {
    connected!(s, {
        assert!(page_with(s, RECORD, "drawing-nobody", "", 0).await.is_err());
        let none = invoke(s, "drawing.get", "", &[("id", "drawing-nobody")]).await;
        assert!(none.failed);
        assert_eq!(none.kind, "form-source-unknown-record");
        for command in ["drawing.create", "drawing.edit", "drawing.delete"] {
            assert!(
                invoke(s, command, "", &[("name", "X")]).await.failed,
                "{command}"
            );
        }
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
        let count = invoke(s, "drawing.list", "", &[("limit", "3")]).await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("drawing-list:3:more", "3")
        );
        let got = invoke(s, "drawing.get", "", &[("id", HOUSE)]).await;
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
            let said = invoke(&c.client, "drawing.get", HOUSE, &[]).await;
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
            let said = invoke(&c.client, "drawing.get", HOUSE, &[]).await;
            assert!(said.failed, "{said:?}");
        })
        .await;
}
