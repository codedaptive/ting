use builder_layers::{open_layer_base, read_layer_currency};
use builder_registry::{register_project, RegisterOptions};
use index_data::ProjectKind;
use shared::test_support::TempDir;
use store_location::database_path_in;
use store_handle::Store;
use store_kit::StoreError;

#[test]
fn opening_a_base_never_falls_back_to_another_folders_index() {
    let root = TempDir::new("base");
    let state = TempDir::new("base-state");
    Store::open_writer(&database_path_in(&root, Some("chosen"))).unwrap().close().unwrap();
    open_layer_base(&state, &root, Some("chosen")).unwrap();
    assert!(matches!(open_layer_base(&state, &root, Some("missing")), Err(StoreError::NoIndex { .. })));
    assert!(!root.join("missing").exists());
    assert!(read_layer_currency(&state, &root).unwrap().is_none());
}

#[test]
fn a_loop_in_recorded_bases_is_refused_before_recursion_exhausts_the_stack() {
    let state = TempDir::new("base-loop-state");
    let root = TempDir::new("base-loop-root");
    let options = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(root.to_string_lossy().into_owned()),
        ..Default::default()
    };
    register_project(&state, &root, &options).unwrap();
    assert!(matches!(open_layer_base(&state, &root, None), Err(StoreError::Unreadable { .. })));
}
