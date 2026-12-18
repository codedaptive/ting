// codechi:test zit
mod integration {
    use super::super::builder_test_support::{indexed_repo, repo};
    use super::super::layer_finished::layer_finished;
    use crate::registry::{drop_marker, register_project, ProjectKind, RegisterOptions};
    use ::repo_state::git::temp_dir;
    use ::store::{location::database_path, LayeredStore, Store};

    #[test]
    fn layer_finished_requires_a_record_and_database_without_a_pending_drop() {
        let state = temp_dir("layer-finished-state");
        let base = indexed_repo("layer-finished-base");
        for (name, finished) in [("no-record", false), ("marker", false), ("missing", false), ("built", true)] {
            let root = repo(name);
            if name != "no-record" {
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..Default::default()
                };
                register_project(&state, &root, &opts).unwrap();
            }
            if name != "missing" {
                let reader = Store::open_reader(&database_path(&base)).unwrap();
                LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
            }
            if name == "marker" {
                std::fs::write(drop_marker(&state, &root), "").unwrap();
            }
            assert_eq!(layer_finished(&state, &root, None), finished, "{name}");
        }
    }
}
