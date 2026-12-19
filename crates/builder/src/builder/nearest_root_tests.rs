// codechi:test zut
use super::nearest_root::nearest_root;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use ::repo_state::git::temp_dir;
use ::store::location::database_path;

#[test]
fn nearest_root_uses_the_closest_index_or_layer_otherwise_the_path() {
    let state = temp_dir("nearest-state");
    for (name, expected) in [("index", "root"), ("layer", "root"), ("none", "root/child")] {
        let dir = temp_dir(name);
        let root = dir.join("root");
        let child = root.join("child");
        std::fs::create_dir_all(&child).unwrap();
        if name == "index" {
            let file = database_path(&root);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, []).unwrap();
        }
        if name == "layer" {
            let opts = RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(dir.display().to_string()),
                ..Default::default()
            };
            register_project(&state, &root, &opts).unwrap();
        }
        assert_eq!(nearest_root(&state, &child, None), dir.join(expected), "{name}");
    }
}
