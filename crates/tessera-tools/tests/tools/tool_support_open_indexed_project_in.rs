use std::path::Path;
use std::time::Duration;

use ::graph_reader::GraphReader;
use ::index_types::IndexOptions;
use ::shared::test_support::TempDir;
use ::store::location::{database_path_in, DEFAULT_INDEX_DIR};
use ::tool_support::project::{open_indexed_project_in, with_indexed_project, IndexedProject};

pub(super) const NAME: &str = "alt-data";

fn build(root: &Path, folder: Option<&str>, source: &str) {
    std::fs::write(root.join("sample.rs"), source).unwrap();
    let result = ::index_project::build_project_index(
        root, &database_path_in(root, folder),
        &IndexOptions { threads: 1, ..IndexOptions::default() },
        Duration::from_secs(5), &mut |_| {}, None,
    ).unwrap();
    assert!(result.success);
}

fn zit_open_in_selects_index_and_its_search_sidecar() {
    let root = TempDir::new("open-in-selects");
    build(&root.path, Some(NAME), "pub fn beta() {}\n");
    {
        let project = IndexedProject::open_in(&root.path, Some(NAME)).unwrap();
        assert_eq!(project.db_path(), root.path.join(NAME).join(::store::location::DATABASE_FILENAME));
        let nodes = project.graph().nodes_by_name("beta");
        assert_eq!(nodes.len(), 1);
        let mut search = project.search().unwrap();
        let matches = search.as_mut().unwrap().phrase_matches(&["beta".into()], false).unwrap();
        assert_eq!(matches.ids, vec![nodes[0].id.clone()]);
    }
    build(&root.path, None, "pub fn alpha() {}\n");
    for (folder, present, absent, dir) in [
        (None, "alpha", "beta", DEFAULT_INDEX_DIR),
        (Some(NAME), "beta", "alpha", NAME),
    ] {
        let project = IndexedProject::open_in(&root.path, folder).unwrap();
        assert_eq!(project.db_path(), root.path.join(dir).join(::store::location::DATABASE_FILENAME));
        assert_eq!(project.graph().nodes_by_name(present).len(), 1, "{present}");
        assert!(project.graph().nodes_by_name(absent).is_empty(), "{absent}");
    }
}

fn zit_open_indexed_project_in_returns_named_handle_or_refuses_missing_index() {
    let root = TempDir::new("open-in-handle");
    build(&root.path, None, "pub fn alpha() {}\n");
    let Err(error) = open_indexed_project_in(&root.path, Some(NAME)) else {
        panic!("opened a missing named index");
    };
    assert!(error.starts_with("Could not open the Ting database"), "{error}");
    build(&root.path, Some(NAME), "pub fn beta() {}\n");
    let handle = open_indexed_project_in(&root.path, Some(NAME)).unwrap();
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("beta").len()), Some(1));
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("alpha").len()), Some(0));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_open_in_selects_index_and_its_search_sidecar,
        zit_open_indexed_project_in_returns_named_handle_or_refuses_missing_index,
    );
}
