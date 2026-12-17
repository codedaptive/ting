//! `IndexedRepo`: a small repository indexed by sync's `index_repo` (with a search sidecar) and the server's
//! open-project table over it, for the tools' end-to-end tests through `Tool::call`.

use std::path::Path;
use std::sync::Arc;

use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::tool_support_project::open_indexed_project;
use ::tool_support_project::IndexedProject;
use ::search_writer::SearchWriter;

/// A repository root, indexed, and the server's table over it. Dropping it removes the folder.
pub struct IndexedRepo {
    pub dir: TempDir,
    pub projects: Arc<OpenProjects>,
}

impl IndexedRepo {
    /// Write `files` (path, text) under a fresh root, index it with one thread, and open the server's table.
    pub fn new(label: &str, files: &[(&str, &str)]) -> IndexedRepo {
        let dir = TempDir::new(&format!("tool-{label}"));
        for (path, text) in files {
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions {
            threads: 1,
            ..IndexOptions::default()
        };
        let result =
            index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
        assert!(result.success);
        store.close().unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        IndexedRepo { dir, projects }
    }

    /// The repository root.
    pub fn root(&self) -> &Path {
        &self.dir.path
    }

    /// The project opened on its own, for reading what a tool's answer should hold.
    pub fn project(&self) -> IndexedProject {
        IndexedProject::open(self.root()).unwrap()
    }
}
