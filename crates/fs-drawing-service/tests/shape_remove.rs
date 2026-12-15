//! `drawing.shape.remove` through the real door, and the rights of both shape commands.
//!
//! Pattern: Scenario test - a real `Guarded<DrawingCore>` called over the socket like the canvas editor.
#![cfg(unix)]

mod common;

use common::edits::{place, remove, shapes};
use common::{me, serve, stranger};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

const HOUSE: &str = "drawing-house";
const LOGO: &str = "drawing-logo";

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
async fn a_shape_is_removed_and_a_group_goes_with_its_children() {
    connected!(s, {
        let (before, _) = shapes(s, LOGO).await;
        let one = remove(s, LOGO, "logo-dot-left", "1").await;
        assert!(!one.failed && one.text == "shape-removed", "{one:?}");
        assert_eq!(shapes(s, LOGO).await.0.len(), before.len() - 1);
        let group = remove(s, LOGO, "logo-mark", "2").await;
        assert!(!group.failed, "{group:?}");
        let (after, revision) = shapes(s, LOGO).await;
        assert_eq!(revision, "3");
        assert_eq!(after.len(), 1, "only the text is left: {after:?}");
        let stale = remove(s, LOGO, "logo-name", "2").await;
        assert!(
            stale.failed && stale.kind == "form-source-conflict",
            "{stale:?}"
        );
        let unknown = remove(s, LOGO, "logo-mark", "3").await;
        assert!(
            unknown.failed && unknown.kind == "form-source-unknown-record",
            "{unknown:?}"
        );
        let unrevised = remove(s, LOGO, "logo-name", "").await;
        assert!(unrevised.failed, "{unrevised:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stranger_may_neither_place_nor_remove() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            for said in [
                place(&c.client, HOUSE, "house-door", ["1", "1", "2", "2"], "1").await,
                remove(&c.client, HOUSE, "house-door", "1").await,
            ] {
                assert!(
                    said.failed && said.kind == "form-source-forbidden",
                    "{said:?}"
                );
            }
        })
        .await;
}
