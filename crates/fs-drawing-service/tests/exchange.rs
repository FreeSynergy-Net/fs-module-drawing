//! SVG import and export through the door: export of a sample, the round trip, hostile files refused with nothing made, the rights.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` called over the socket like a frontend.
#![cfg(unix)]

mod common;

use common::{all, field, invoke, me, page_with, serve, stranger};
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

async fn total(s: &form_source::Client) -> Option<u64> {
    page_with(s, ROWS, "all", "", 0).await.unwrap().total
}

async fn export_of(s: &form_source::Client, id: &str) -> String {
    let said = invoke(s, "drawing.export", id, &[], "").await;
    assert!(!said.failed, "{said:?}");
    said.text
}

#[tokio::test(flavor = "current_thread")]
async fn a_drawing_is_exported_as_svg_and_the_same_drawing_gives_the_same_bytes() {
    connected!(s, {
        let svg = export_of(s, HOUSE).await;
        assert!(svg.starts_with("<?xml") && svg.contains("<svg "), "{svg}");
        assert_eq!(svg, export_of(s, HOUSE).await);
        let unknown = invoke(s, "drawing.export", "drawing-nope", &[], "").await;
        assert!(unknown.failed && unknown.kind == "form-source-unknown-record");
        let extra = invoke(s, "drawing.export", HOUSE, &[("format", "png")], "").await;
        assert!(extra.failed && extra.kind == "form-source-bad-arguments");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_exported_drawing_comes_back_as_a_new_drawing_with_the_same_shapes() {
    connected!(s, {
        let before = total(s).await.unwrap();
        for id in [HOUSE, "drawing-logo"] {
            let svg = export_of(s, id).await;
            let made = invoke(s, "drawing.import", "", &[("svg", &svg)], "").await;
            assert!(!made.failed, "{id}: {made:?}");
            assert!(made.text.starts_with("drawing-imported"), "{made:?}");
            assert_ne!(made.record, id, "an import is always a new drawing");
            let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
            let again = export_of(s, &made.record).await;
            assert_eq!(
                again.matches('<').count(),
                svg.matches('<').count(),
                "{id}: the same elements"
            );
            assert!(all(&open.rows[0], "shape").len() > 1);
            assert_eq!(field(&open.rows[0], "name"), "Imported drawing");
        }
        assert_eq!(total(s).await.unwrap(), before + 2);
    });
}

const HOSTILE: [(&str, &str); 4] = [
    (
        "entities",
        include_str!("../../fs-format-svg/tests/fixtures/billion_laughs.svg"),
    ),
    (
        "xxe",
        include_str!("../../fs-format-svg/tests/fixtures/xxe_file.svg"),
    ),
    (
        "truncated",
        include_str!("../../fs-format-svg/tests/fixtures/truncated.svg"),
    ),
    ("not svg", "<html><body>hello</body></html>"),
];

#[tokio::test(flavor = "current_thread")]
async fn a_hostile_or_broken_file_is_refused_and_nothing_is_made() {
    connected!(s, {
        let before = total(s).await;
        for (what, text) in HOSTILE {
            let said = invoke(s, "drawing.import", "", &[("svg", text)], "").await;
            assert!(
                said.failed
                    && ["form-source-rejected", "form-source-too-large"]
                        .contains(&said.kind.as_str()),
                "{what}: {said:?}"
            );
        }
        let empty = invoke(s, "drawing.import", "", &[("svg", "")], "").await;
        assert!(empty.failed, "{empty:?}");
        assert_eq!(total(s).await, before);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_file_beyond_the_byte_bound_is_too_large_before_it_is_read() {
    connected!(s, {
        let big = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\">{}</svg>",
            " ".repeat(4_200_000)
        );
        let said = invoke(s, "drawing.import", "", &[("svg", &big)], "").await;
        assert!(
            said.failed && said.kind == "form-source-too-large",
            "{said:?}"
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_script_is_never_carried_and_what_is_left_out_is_counted() {
    connected!(s, {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"20\" height=\"10\"><rect x=\"1\" y=\"1\" width=\"5\" height=\"5\"/><script>alert(1)</script><image href=\"http://x.test/a.png\"/></svg>";
        let made = invoke(s, "drawing.import", "", &[("svg", svg)], "").await;
        if made.failed {
            assert_eq!(made.kind, "form-source-rejected", "{made:?}");
        } else {
            assert!(made.text.contains("-left-out"), "{made:?}");
            let out = export_of(s, &made.record).await;
            assert!(
                !out.contains("script") && !out.contains("alert") && !out.contains("http://x.test")
            );
        }
    });
}

#[tokio::test(flavor = "current_thread")]
async fn shapes_are_added_at_the_revision_the_caller_saw() {
    connected!(s, {
        let one = "[[shape]]\nkind = \"rect\"\nid = \"extra\"\nstyle = \"stroke.default\"\nx = \"0\"\ny = \"0\"\nwidth = \"3\"\nheight = \"4\"\n";
        let before = page_with(s, RECORD, HOUSE, "", 0).await.unwrap();
        let count = all(&before.rows[0], "shape").len();
        let said = invoke(s, "drawing.shape.add", HOUSE, &[("shapes", one)], "1").await;
        assert!(!said.failed, "{said:?}");
        let after = page_with(s, RECORD, HOUSE, "", 0).await.unwrap();
        assert_eq!(all(&after.rows[0], "shape").len(), count + 1);
        assert_eq!(after.rows[0].3, "2");
        let stale = invoke(s, "drawing.shape.add", HOUSE, &[("shapes", one)], "1").await;
        assert!(
            stale.failed && stale.kind == "form-source-conflict",
            "{stale:?}"
        );
        let twice = invoke(s, "drawing.shape.add", HOUSE, &[("shapes", one)], "2").await;
        assert!(
            twice.failed && twice.kind == "form-source-rejected",
            "the id is taken: {twice:?}"
        );
        let none = invoke(s, "drawing.shape.add", HOUSE, &[("shapes", "")], "2").await;
        assert!(none.failed, "{none:?}");
        let unrevised = invoke(s, "drawing.shape.add", HOUSE, &[("shapes", one)], "").await;
        assert!(unrevised.failed, "{unrevised:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stranger_may_neither_import_nor_export() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"2\" height=\"2\"/>";
            for said in [
                invoke(&c.client, "drawing.import", "", &[("svg", svg)], "").await,
                invoke(&c.client, "drawing.export", HOUSE, &[], "").await,
            ] {
                assert!(
                    said.failed && said.kind == "form-source-forbidden",
                    "{said:?}"
                );
            }
        })
        .await;
}
