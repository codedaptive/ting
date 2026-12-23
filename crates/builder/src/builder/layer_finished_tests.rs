// codechi:test zit
mod integration {
    use super::super::builder_test_support::{indexed_repo, repo};
    use super::super::layer_finished::layer_finished;
    use super::super::layer_settled::layer_settled;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use ::repo_state::git::temp_dir;
    use ::store::{location::database_path, LayeredStore, MetadataWrites, Store};

    #[test]
    fn layer_finished_requires_a_record_and_database() {
        let state = temp_dir("layer-finished-state");
        for (name, finished, settled) in [
            ("no-record", false, false),
            ("missing", false, false),
            ("unbuilt", false, false),
            ("built", true, true),
            ("marked-after-finish", true, false),
            ("incomplete-base", true, true),
        ] {
            let base = indexed_repo("layer-finished-base");
            let writer = Store::open_writer(&database_path(&base)).unwrap();
            writer.set_metadata(::index::INDEXED_AT_COMMIT_KEY, "abc", 1).unwrap();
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
                let layer = LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
                if name != "unbuilt" {
                    layer.finish_index_job(&Default::default(), &[(::index::INDEXED_AT_COMMIT_KEY, "abc")], 1).unwrap();
                }
                if name == "marked-after-finish" {
                    layer.set_metadata(::index::overlay::OVERLAY_BUILD_KEY, "1", 2).unwrap();
                }
            }
            if name == "incomplete-base" {
                writer.begin_index_job(2).unwrap();
            }
            assert_eq!(layer_finished(&state, &root, None), finished, "{name}");
            assert_eq!(layer_settled(&state, &root, None), settled, "{name}");
        }
    }
}
