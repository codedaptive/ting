// codechi:test zit
use super::engine_ensure_start_tests::Probe;
use super::OverlayOpen;
use ::builder::registry::{layer_path, ProjectKind, ProjectLayer};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::shared::test_repo::TempDir;
use ::store::location::{database_path, database_path_in};
use ::store::{LayeredStore, Store, StoreBatch};
use std::path::Path;

fn finished_store(path: &Path) {
    let store = Store::open_writer(path).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "abc")], 1).unwrap();
    store.close().unwrap();
}

pub(crate) fn overlay(state: &Path, root: &Path, base: &Path, folder: Option<&str>, finished: Option<bool>) {
    std::fs::create_dir_all(base).unwrap();
    let record = ProjectLayer {
        root: root.display().to_string(),
        kind: ProjectKind::Overlay,
        base: base.display().to_string(),
    };
    let path = layer_path(state, &record.root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
    let at = |dir: &Path| folder.map_or_else(|| database_path(dir), |_| database_path_in(dir, folder));
    match finished {
        Some(true) => {
            if !at(base).is_file() {
                finished_store(&at(base));
            }
            let reader = Store::open_reader(&at(base)).unwrap();
            let layer = LayeredStore::create(&at(root), Box::new(reader)).unwrap();
            layer.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "abc")], 1).unwrap();
        }
        Some(false) => Store::open_writer(&at(root)).unwrap().close().unwrap(),
        None => {}
    }
}

#[test]
fn zut_registered_overlay_open_gates_the_lowest_unfinished_layer_without_waiting() {
    let rows = [
        ("plain", None, false, true, None),
        ("removed", None, false, true, None),
        ("missing", None, false, true, Some(Some("top"))),
        ("finished", Some(true), false, true, Some(None)),
        ("plain index over a built base", None, false, true, Some(Some("top"))),
        ("stack", None, true, true, Some(Some("mid"))),
    ];
    for (case, built, stacked, needs, expected) in rows {
        let tmp = TempDir::new("overlay-gate");
        let anchor = tmp.path.canonicalize().unwrap();
        let state = anchor.join("state");
        let top = anchor.join("top");
        let mid = anchor.join("mid");
        let folder = Some(".named");
        std::fs::create_dir(&top).unwrap();
        std::fs::create_dir(&mid).unwrap();
        if case != "plain" {
            overlay(&state, &top, &mid, folder, built);
        }
        if case == "plain index over a built base" {
            finished_store(&database_path_in(&mid, folder));
            finished_store(&database_path_in(&top, folder));
        }
        if case == "removed" {
            std::fs::remove_dir(&mid).unwrap();
        }
        if stacked {
            overlay(&state, &mid, &anchor.join("base"), folder, None);
        }
        let probe = Probe::new(Some(state));
        let root = top.clone();
        let start = anchor.clone();
        let gate = probe.prompt(move |e| e.registered_overlay_open(&root, &start, folder, needs));
        match expected {
            Some(Some(name)) => {
                let prefix = format!("Ting is building the index for {}.", anchor.join(name).display());
                assert!(matches!(gate, Some(OverlayOpen::Building(note)) if note.starts_with(&prefix)), "{case}");
            }
            Some(None) => assert_eq!(gate, Some(OverlayOpen::Finished), "{case}"),
            None if case == "removed" => {
                assert_eq!(gate, Some(OverlayOpen::Failed(format!("{} is gone", mid.display()))));
            }
            None => assert_eq!(gate, None, "{case}"),
        }
        if needs && !matches!(case, "plain" | "removed") {
            probe.expect(&top, &anchor, folder);
        } else {
            probe.idle();
        }
    }
}
