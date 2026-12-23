// codechi:test zit
use super::engine_ensure_start_tests::Probe;
use super::engine_registered_overlay_open_tests::overlay;
use ::builder::read_layer_currency_in;
use ::index::overlay::{OverlayCurrency, OVERLAY_BUILD_KEY};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::LAYER_SCOPE_DIGEST_KEY;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use ::store::{LayeredStore, Store, StoreBatch};

#[test]
fn overlay_updating_requires_a_previous_build_and_a_layer_not_caught_up() {
    use OverlayCurrency::{Current, Marked, Stale};
    for (case, registered, currency, digest, expected) in [
        ("catch-up", true, Marked, "prior", true),
        ("first build", true, Marked, "", false),
        ("finished", true, Current, "prior", false),
        ("stale after a finished build", true, Stale, "prior", true),
        ("not registered", false, Marked, "prior", false),
    ] {
        let tmp = TempDir::new("overlay-updating");
        let anchor = tmp.path.canonicalize().unwrap();
        let state = anchor.join("state");
        let root = anchor.join("top");
        let base = anchor.join("base");
        let folder = Some(".named");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&base).unwrap();
        overlay(&state, &root, &base, folder, Some(true));
        let reader = Store::open_reader(&database_path_in(&base, folder)).unwrap();
        let layer = LayeredStore::open(&database_path_in(&root, folder), Box::new(reader)).unwrap();
        let mark = if currency == Marked { "1" } else { "" };
        let metadata = [(OVERLAY_BUILD_KEY, mark), (LAYER_SCOPE_DIGEST_KEY, digest)];
        layer.finish_index_job(&StoreBatch::default(), &metadata, 2).unwrap();
        drop(layer);
        if currency == Stale {
            let writer = Store::open_writer(&database_path_in(&base, folder)).unwrap();
            let files = [::shared::FileRecord {
                path: "added.rs".into(),
                content_hash: "new".into(),
                language: ::shared::Language::Rust,
                size: 1,
                modified_at: 3,
                indexed_at: 3,
                node_count: 0,
                errors: None,
                test_level: None,
                generated: Some(false),
            }];
            let batch = StoreBatch { files: &files, ..Default::default() };
            writer.finish_index_job(&batch, &[(INDEXED_AT_COMMIT_KEY, "def")], 3).unwrap();
            writer.close().unwrap();
        }
        assert_eq!(read_layer_currency_in(&state, &root, folder).unwrap(), Some(currency), "{case}");
        let probe = Probe::new(Some(if registered { state } else { anchor.join("other") }));
        assert_eq!(probe.prompt(move |e| e.overlay_updating(&root, folder)), expected, "{case}");
        probe.idle();
    }
}
