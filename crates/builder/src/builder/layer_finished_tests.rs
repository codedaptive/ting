// codechi:test zit
mod integration {
    use super::super::builder_test_support::{idle_shared, indexed_repo, repo};
    use super::super::layer_finished::layer_finished;
    use super::super::layer_settled::layer_settled;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use ::store::{location::database_path, LayeredStore, MetadataWrites, Store};

    #[test]
    fn layer_finished_requires_a_record_and_database() {
        let (shared, _recorded) = idle_shared("layer-finished-state");
        let state = &shared.options.state_dir;
        for (name, finished, settled, usable_as_base) in [
            ("no-record", false, false, false),
            ("missing", false, false, false),
            ("unbuilt", false, false, false),
            ("built", true, true, true),
            ("marked-after-finish", true, false, true),
            ("incomplete-base", true, true, true),
            ("marked", true, false, true),
            ("marked-no-commit", true, false, false),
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
                register_project(state, &root, &opts).unwrap();
            }
            if name != "missing" {
                let reader = Store::open_reader(&database_path(&base)).unwrap();
                let layer = LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
                if name == "marked-no-commit" {
                    layer.finish_index_job(&Default::default(), &[], 1).unwrap();
                } else if name != "unbuilt" {
                    layer.finish_index_job(&Default::default(), &[(::index::INDEXED_AT_COMMIT_KEY, "abc")], 1).unwrap();
                }
                if name == "marked-after-finish" {
                    layer.set_metadata(::index::overlay::OVERLAY_BUILD_KEY, "1", 2).unwrap();
                } else if name.starts_with("marked") {
                    let handle = layer.into_store();
                    handle.begin_index_job(2).unwrap();
                    handle.set_metadata(::index::overlay::OVERLAY_BUILD_KEY, "1", 2).unwrap();
                }
            }
            if name == "incomplete-base" {
                writer.begin_index_job(2).unwrap();
            }
            assert_eq!(layer_finished(state, &root, None), finished, "{name}");
            assert_eq!(layer_settled(&shared, &root, None), settled, "{name}");
            assert_eq!(crate::build_finished(state, &root, None), usable_as_base, "{name}");
        }
    }
}
