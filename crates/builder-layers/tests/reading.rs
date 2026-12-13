use builder_layers::{open_layer_base, read_layer_currency};
use builder_registry::{register_project, RegisterOptions};
use index_data::ProjectKind;
use repo_state::git::temp_dir;
use store::{location::database_path_in, Store, StoreError};

#[test]
fn opening_a_base_never_falls_back_to_another_folders_index() {
    let root = temp_dir("base");
    let state = temp_dir("base-state");
    Store::open_writer(&database_path_in(&root, Some("chosen"))).unwrap().close().unwrap();
    open_layer_base(&state, &root, Some("chosen")).unwrap();
    assert!(matches!(open_layer_base(&state, &root, Some("missing")), Err(StoreError::NoIndex { .. })));
    assert!(!root.join("missing").exists());
    assert!(read_layer_currency(&state, &root).unwrap().is_none());
}

#[test]
fn a_loop_in_recorded_bases_is_refused_before_recursion_exhausts_the_stack() {
    let state = temp_dir("base-loop-state");
    let root = temp_dir("base-loop-root");
    let options = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(root.to_string_lossy().into_owned()),
        ..Default::default()
    };
    register_project(&state, &root, &options).unwrap();
    assert!(matches!(open_layer_base(&state, &root, None), Err(StoreError::Unreadable { .. })));
}
