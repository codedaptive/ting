// codechi:test zit
use super::engine_ensure_start_tests::Probe;
use super::engine_registered_overlay_open_tests::overlay;
use ::index::overlay::OVERLAY_BUILD_KEY;
use ::repo_state::LAYER_SCOPE_DIGEST_KEY;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use ::store::{LayeredStore, Store, StoreBatch};

#[test]
fn overlay_updating_requires_a_previous_build_on_a_marked_overlay() {
    for (case, registered, mark, digest, expected) in [
        ("catch-up", true, "1", "prior", true),
        ("first build", true, "1", "", false),
        ("finished", true, "", "prior", false),
        ("not registered", false, "1", "prior", false),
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
        let metadata = [(OVERLAY_BUILD_KEY, mark), (LAYER_SCOPE_DIGEST_KEY, digest)];
        layer.finish_index_job(&StoreBatch::default(), &metadata, 2).unwrap();
        drop(layer);
        let probe = Probe::new(Some(if registered { state } else { anchor.join("other") }));
        assert_eq!(probe.prompt(move |e| e.overlay_updating(&root, folder)), expected, "{case}");
        probe.idle();
    }
}
