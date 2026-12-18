// codechi:test zut
use super::build_finished::build_finished;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use ::repo_state::git::temp_dir;
use ::store::location::database_path;

#[test]
fn build_finished_is_false_without_a_finished_index_of_either_kind() {
    for (name, overlay, file) in [
        ("plain-no-index", false, None),
        ("plain-not-a-store", false, Some("not sqlite")),
        ("overlay-no-layer", true, None),
        ("overlay-not-a-store", true, Some("not sqlite")),
    ] {
        let state = temp_dir("build-finished-state");
        let root = temp_dir(name);
        if overlay {
            let opts = RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(temp_dir("build-finished-base").to_string_lossy().into_owned()),
                ..Default::default()
            };
            register_project(&state, &root, &opts).unwrap();
        }
        if let Some(bytes) = file {
            std::fs::create_dir_all(database_path(&root).parent().unwrap()).unwrap();
            std::fs::write(database_path(&root), bytes).unwrap();
        }
        assert!(!build_finished(&state, &root, None), "{name}");
    }
}
