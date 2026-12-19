// codechi:test zut
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use super::{count_layer_changes, LayerScope, PendingChangeCounts};
use crate::fake_vcs::FakeVcs;
use crate::{temp_dir, ChangeKind, ChangedPath, Revision};
use ::shared::{FileRecord, Language};
use ::source_files::hash_content;

#[test]
fn counts_and_classifies_only_layer_candidates_once() {
    let root = temp_dir("count-layer");
    let mut records = HashMap::new();
    for path in ["edit.rs", "gone.rs", "held.rs", "previous.rs", "outside.rs"] {
        records.insert(path, FileRecord {
            path: path.into(),
            content_hash: hash_content("fn old() {}"),
            language: Language::Rust,
            size: 0,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            test_level: None,
            generated: None,
            reads_env: None,
        });
    }
    for path in ["edit.rs", "new.rs", "outside.rs"] {
        std::fs::write(root.join(path), "fn new() {}").unwrap();
    }
    for path in ["held.rs", "previous.rs"] {
        std::fs::write(root.join(path), "fn old() {}").unwrap();
    }
    let vcs = FakeVcs {
        revision: Box::new(|_| Ok(Revision("head".into()))),
        changed_between: Box::new(|_, from, to| {
            assert_eq!((from.0.as_str(), to.0.as_str()), ("recorded", "head"));
            Ok(vec![
                ChangedPath { path: "edit.rs".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "gone.rs".into(), kind: ChangeKind::Deleted },
            ])
        }),
        dirty_paths: Box::new(|_| Ok(vec!["new.rs".into(), "edit.rs".into()])),
        tracked_entries: Box::new(|_| Ok(Vec::new())),
        ..Default::default()
    };
    let layer = LayerScope {
        recorded: Revision("recorded".into()),
        previous: vec!["previous.rs".into()],
        held: ["held.rs".into(), "edit.rs".into()].into(),
    };
    let mut reads = 0;
    let scoped = RefCell::new(Vec::new());
    let sparse_reads = Cell::new(0);
    let counts = count_layer_changes(
        &root,
        &vcs,
        &layer,
        &mut |paths: &[&str]| {
            reads += 1;
            assert_eq!(paths, ["edit.rs", "gone.rs", "held.rs", "new.rs", "previous.rs"]);
            Ok(paths.iter().filter_map(|path| records.get(*path).cloned()).collect())
        },
        &|path| {
            scoped.borrow_mut().push(path.to_owned());
            true
        },
        &|| {
            sparse_reads.set(sparse_reads.get() + 1);
            HashSet::new()
        },
    ).unwrap();
    assert_eq!(counts, Some(PendingChangeCounts { added: 1, modified: 1, removed: 1 }));
    assert_eq!(reads, 1);
    assert_eq!(scoped.into_inner(), ["new.rs"]);
    assert_eq!(sparse_reads.get(), 1);
}
