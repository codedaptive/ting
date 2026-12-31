// codechi:test zit
use super::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use ::store::Store;
use std::sync::Arc;

#[test]
fn zit_index_has_revision_distinguishes_missing_unreadable_and_recorded_revisions() {
    #[derive(Debug)]
    enum Reader {
        Unwired,
        Fenced,
        Failed,
        Missing,
        Index(Option<&'static str>),
    }
    for (reader, expected) in [
        (Reader::Unwired, false),
        (Reader::Fenced, true),
        (Reader::Failed, true),
        (Reader::Missing, false),
        (Reader::Index(None), false),
        (Reader::Index(Some("")), false),
        (Reader::Index(Some("abc")), true),
    ] {
        let tmp = TempDir::new("index-has-revision");
        let db = database_path_in(&tmp.path, Some(".custom"));
        let revision = match reader {
            Reader::Failed => Some(None),
            Reader::Index(revision) => Some(revision),
            _ => None,
        };
        if let Some(revision) = revision {
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            let writer = Store::open_writer(&db).unwrap();
            if let Some(value) = revision {
                writer.set_metadata(::index::INDEXED_AT_COMMIT_KEY, value, 1).unwrap();
            }
            writer.close().unwrap();
        }
        let projects = OpenProjects::new(open_fake_project(), None);
        let projects = match reader {
            Reader::Unwired | Reader::Fenced => projects,
            Reader::Failed => projects.with_index_reader(Arc::new(|_, _| Err("open failed".into()))),
            Reader::Missing | Reader::Index(_) => projects.with_index_reader(Arc::new(move |_, folder| {
                assert_eq!(folder, Some(".custom"));
                Ok(Box::new(Store::open_reader(&db).map_err(|error| error.to_string())?))
            })),
        };
        let engine = Engine::new(ToolRegistry::new(), projects);
        let answer = match reader {
            Reader::Fenced => engine.projects.release_fenced_in(&tmp.path, Some(".custom"), || {
                engine.index_has_revision(&tmp.path, Some(".custom"))
            }),
            _ => engine.index_has_revision(&tmp.path, Some(".custom")),
        };
        assert_eq!(answer, expected, "{reader:?}");
    }
}
