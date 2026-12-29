// codechi:test zit
use super::revision_recorded::revision_recorded;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::{init_repo, TempDir};
use ::store::location::database_path_in;
use ::store::Store;
use std::sync::Arc;

#[test]
fn zit_revision_recorded_checks_the_folder_before_its_index() {
    #[derive(Debug)]
    enum Case {
        Plain,
        Indexed,
        Committed,
    }
    for (case, expected) in [(Case::Plain, false), (Case::Indexed, true), (Case::Committed, true)] {
        let tmp = TempDir::new("revision-recorded");
        let projects = OpenProjects::new(open_fake_project(), None);
        let projects = match case {
            Case::Plain => projects,
            Case::Indexed => {
                let db = database_path_in(&tmp.path, Some(".custom"));
                std::fs::create_dir_all(db.parent().unwrap()).unwrap();
                let writer = Store::open_writer(&db).unwrap();
                writer.set_metadata(::index::INDEXED_AT_COMMIT_KEY, "abc", 1).unwrap();
                writer.close().unwrap();
                projects.with_index_reader(Arc::new(move |_, folder| {
                    assert_eq!(folder, Some(".custom"));
                    Ok(Box::new(Store::open_reader(&db).map_err(|error| error.to_string())?))
                }))
            }
            Case::Committed => {
                init_repo(&tmp.path);
                projects.with_index_reader(Arc::new(|_, _| panic!("HEAD already records a revision")))
            }
        };
        let engine = Arc::new(Engine::new(ToolRegistry::new(), projects));
        assert_eq!(revision_recorded(&engine, &tmp.path, Some(".custom"))(), expected, "{case:?}");
    }
}
