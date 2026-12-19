// codechi:test rit
use std::sync::Arc;

use ::shared::Language;
use ::store::location::database_path;
use ::store::{LayeredStore, Store};

use super::indexed_project::IndexedProject;
use super::test_project::TestProject;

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
