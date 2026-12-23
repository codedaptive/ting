// codechi:test rit
use std::sync::Arc;

use ::shared::Language;
use ::store::location::database_path;
use ::store::{IndexCompletion, LayeredStore, StateRead, Store, StoreBatch};

use super::super::indexed_project::IndexedProject;
use super::super::test_project::TestProject;
use crate::completeness::{index_state_json, state_completeness_waiting, CompletenessReason, ReasonKind};

#[test]
fn rit_two_overlays_load_the_base_sidecar_once_on_first_search() {
    let base = TestProject::new("overlay-base", &[("a.rs", Language::Rust, 3)], true);
    let [a, b] = ["overlay-a", "overlay-b"].map(|name| {
        let overlay = base.root().join(name);
        std::fs::create_dir(&overlay).unwrap();
        LayeredStore::create(
            &database_path(&overlay),
            Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
        )
        .unwrap();
        IndexedProject::open_overlay(&overlay, &[base.root().to_path_buf()]).unwrap()
    });
    assert!(a.search.lock().unwrap().is_empty());
    assert!(b.search.lock().unwrap().is_empty());
    assert!(Arc::ptr_eq(&a.search, &b.search));
    assert!(a.search().unwrap().is_some());
    assert_eq!(a.search.lock().unwrap().len(), 1);
    let lease = b.search().unwrap();
    assert!(lease.is_some());
    assert!(a.search.lock().unwrap().is_empty());
    drop(lease);
    assert_eq!(a.search.lock().unwrap().len(), 1);
}

#[test]
fn rit_incomplete_index_detail_names_only_the_unfinished_base_folder() {
    let base = TestProject::new("incomplete-overlay-base", &[("a.rs", Language::Rust, 1)], false);
    base.leave_unfinished(2);
    let overlay = base.root().join("incomplete-overlay");
    std::fs::create_dir(&overlay).unwrap();
    let layer = LayeredStore::create(
        &database_path(&overlay),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    )
    .unwrap();
    layer.begin_index_job(1_000).unwrap();
    layer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
    drop(layer);

    let project = IndexedProject::open_overlay(&overlay, &[base.root().to_path_buf()]).unwrap();
    let (outcome, waiting) = project.read_state_counted(|_| Ok(())).unwrap();
    let StateRead::Read { states, .. } = outcome else { panic!("overlay state did not settle") };
    assert_eq!(
        states.iter().map(|state| state.completion).collect::<Vec<_>>(),
        vec![IndexCompletion::Complete, IndexCompletion::Incomplete],
    );
    assert_eq!(
        state_completeness_waiting(&states, waiting).map(|judged| judged.reasons),
        Some(vec![CompletenessReason {
            kind: ReasonKind::IncompleteIndex,
            detail: format!(
                "the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution",
                index_state_json(&states)[1]["folder"].as_str().unwrap(),
            ),
        }]),
    );
}
