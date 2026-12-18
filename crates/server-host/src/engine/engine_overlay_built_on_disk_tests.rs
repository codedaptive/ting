// codechi:test zit
use super::engine_ensure_start_tests::Probe;
use super::engine_registered_overlay_open_tests::overlay;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use ::store::{Store, StoreBatch};

#[test]
fn zut_overlay_built_on_disk_reads_the_registry_and_the_layer_index() {
    let rows = [
        ("not registered, plain index", false, None, None),
        ("registered, no layer index", true, None, Some(false)),
        ("registered, layer index written", true, Some(true), Some(true)),
    ];
    for (case, registered, built, expected) in rows {
        let tmp = TempDir::new("overlay-on-disk");
        let anchor = tmp.path.canonicalize().unwrap();
        let state = anchor.join("state");
        let top = anchor.join("top");
        let base = anchor.join("base");
        let folder = Some(".named");
        std::fs::create_dir(&top).unwrap();
        std::fs::create_dir(&base).unwrap();
        if registered {
            overlay(&state, &top, &base, folder, built);
        } else {
            let store = Store::open_writer(&database_path_in(&top, folder)).unwrap();
            store.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
            store.close().unwrap();
        }
        let probe = Probe::new(Some(state));
        let root = top.clone();
        let answer = probe.prompt(move |e| e.overlay_built_on_disk(&root, folder));
        assert_eq!(answer, expected, "{case}");
        probe.idle();
    }
}
