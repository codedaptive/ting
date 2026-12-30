// codechi:test rit
//! objc-member-type-refs.test.ts:176-184 (fork 4fdda779): adding a header rebinds an existing member type.

use super::indexed_repo::IndexedRepo;
use ::index::project_index::sync_project_with_store;
use ::index::IndexOptions;
use ::shared::{EdgeKind, NodeKind, ReferenceKind};
use ::store::location::database_path;
use ::store::Store;
use ::watcher::ChangeSet;

#[test]
fn rit_objc_indexed_incremental_sync_resolves_member_type_when_its_header_is_added() {
    let repo = IndexedRepo::new(
        "objc-members-late",
        &[(
            "Holder.h",
            "#import \"Late.h\"\nstruct holder { late_t *l; };\n@interface H\n@end\n",
        )],
    );
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    let holder = store
        .nodes_by_name("holder")
        .unwrap()
        .into_iter()
        .find(|node| node.kind == NodeKind::Struct)
        .expect("extracted holder struct");
    assert!(store
        .edges_out(&holder.id, &[EdgeKind::References])
        .unwrap()
        .is_empty());
    let pending = store
        .references_from_nodes(&[&holder.id], &[ReferenceKind::Edge(EdgeKind::References)])
        .unwrap();
    assert!(
        pending.iter().any(|r| r.reference_name == "late_t"),
        "the original extracted member reference must exist: {pending:?}"
    );

    std::fs::write(
        repo.root().join("Late.h"),
        "typedef struct late { int x; } late_t;\n@interface Late\n@end\n",
    )
    .unwrap();
    let changes = ChangeSet {
        changed: vec!["Late.h".into()],
        ..ChangeSet::default()
    };
    let mut search = None;
    let synced = sync_project_with_store(
        repo.root(),
        &store,
        &mut search,
        &changes,
        &IndexOptions {
            threads: 1,
            ..IndexOptions::default()
        },
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(synced.added, ["Late.h"]);
    assert!(
        synced.modified.is_empty(),
        "the holder is not rewritten: {synced:?}"
    );
    let references = store
        .edges_out(&holder.id, &[EdgeKind::References])
        .unwrap();
    let targets: Vec<_> = references
        .iter()
        .map(|edge| {
            let target = store
                .node_by_id(&edge.target)
                .unwrap()
                .expect("stored target");
            (target.kind, target.name, target.file_path)
        })
        .collect();
    assert_eq!(
        targets,
        [(NodeKind::Struct, "late_t".to_string(), "Late.h".to_string())]
    );
}
