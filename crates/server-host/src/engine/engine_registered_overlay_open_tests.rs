// codechi:test zit
use super::engine_ensure_start_tests::Probe;
use ::builder::registry::{layer_path, ProjectKind, ProjectLayer};
use ::shared::test_repo::TempDir;
use ::store::location::{database_path, database_path_in};
use ::store::{Store, StoreBatch};
use std::path::Path;

pub(crate) fn overlay(state: &Path, root: &Path, base: &Path, folder: Option<&str>, finished: Option<bool>) {
    let record = ProjectLayer {
        root: root.display().to_string(),
        kind: ProjectKind::Overlay,
        base: base.display().to_string(),
    };
    let path = layer_path(state, &record.root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
    if let Some(built) = finished {
        let path = folder.map_or_else(|| database_path(root), |_| database_path_in(root, folder));
        let store = Store::open_writer(&path).unwrap();
        if built {
            store.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        }
        store.close().unwrap();
    }
}

#[test]
fn zut_registered_overlay_open_gates_the_lowest_unfinished_layer_without_waiting() {
    let rows = [
        ("plain", None, false, true, None),
        ("missing", None, false, true, Some(Some("top"))),
        ("finished", Some(true), false, true, Some(None)),
        ("plain index over a built base", Some(true), false, true, Some(Some("top"))),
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
            let store = Store::open_writer(&database_path_in(&mid, folder)).unwrap();
            store.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
            store.close().unwrap();
        }
        if stacked {
            overlay(&state, &mid, &anchor.join("base"), folder, None);
        }
        let probe = Probe::new(Some(state));
        let root = top.clone();
        let start = anchor.clone();
        let gate = probe.prompt(move |e| e.registered_overlay_open(&root, &start, folder, needs));
        match expected {
            Some(Some(name)) => assert!(gate.unwrap().unwrap().starts_with(&format!(
                "Ting is building the index for {}.", anchor.join(name).display()
            )), "{case}"),
            Some(None) => assert_eq!(gate, Some(None), "{case}"),
            None => assert_eq!(gate, None, "{case}"),
        }
        if needs && case != "plain" {
            probe.expect(&top, &anchor, folder);
        } else {
            probe.idle();
        }
    }
}
