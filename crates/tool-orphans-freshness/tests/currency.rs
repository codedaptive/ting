use tool_orphans_fake::FakeStore;
use source_memory::MemorySource;
use source_model::hash_content;
use std::path::Path;
use tool_orphans_freshness::check_index_currency;
use tool_support_diff::{ChangeStatus, ChangedFile};

#[test]
fn currency_follows_links_and_compares_only_recorded_readable_changes() {
    let root = Path::new("/fixture");
    let mut sources = MemorySource::default();
    sources.insert("/elsewhere/a.rs", "new", 2);
    sources.symlink(root.join("link.rs"), "/elsewhere/a.rs");
    for name in ["same.rs", "later.rs", "unindexed.rs", "deleted.rs"] {
        sources.insert(root.join(name), "new", 2);
    }
    let mut graph = FakeStore::default();
    for path in ["same.rs", "later.rs", "link.rs", "gone.rs", "deleted.rs"] {
        let hash = hash_content(if path == "same.rs" { "new" } else { "old" });
        graph.hashes.insert(path.into(), Ok(hash));
    }
    let files: Vec<_> = ["later.rs", "same.rs", "gone.rs", "unindexed.rs", "link.rs", "deleted.rs"]
        .into_iter().map(|path| ChangedFile {
            status: if path == "deleted.rs" { ChangeStatus::Deleted } else { ChangeStatus::Modified },
            path: path.into(), old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false,
        }).collect();
    assert_eq!(check_index_currency(&graph, &sources, root, &files).unwrap(), ["later.rs", "link.rs"]);
    assert!(check_index_currency(&graph, &sources, root, &[]).unwrap().is_empty());
}

#[test]
fn failed_index_read_stops_before_the_file_is_checked() {
    let mut graph = FakeStore::default();
    let error = graph_data::GraphError::Unreadable("unavailable".into());
    graph.hashes.insert("a.rs".into(), Err(error.clone()));
    let file = ChangedFile {
        path: "a.rs".into(), status: ChangeStatus::Added, old_path: None,
        ranges: vec![], hunks: vec![], ranges_unread: false,
    };
    assert_eq!(check_index_currency(&graph, &MemorySource::default(), Path::new("/fixture"), &[file]), Err(error));
}
