//! Prerequisites are visible to later batches, and a failed batch makes no writes.

use resolve_store_driver::resolve_store_references_with_progress;
use ::extract::extract_file;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::UnresolvedReference;
use ::store::StoreBatch;
use ::store::StoreError;

const FILES: [(&str, &str); 2] = [
    (
        "A.swift",
        "protocol Runner {}\nstruct MyTool: ParsableCommand, Runner {\n    func run() {}\n}\n",
    ),
    ("B.swift", "func f() {\n    MyTool.main()\n}\n"),
];

/// The two Swift files extracted into a store, each reference stored with its file and language.
fn project() -> TempStore {
    let t = TempStore::new("persist-batch");
    for (path, content) in FILES {
        t.write(path, content);
        let mut found = extract_file(path, content, Language::Swift).expect("extract");
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(Language::Swift);
        }
        let record = FileRecord {
            path: path.into(),
            content_hash: "h".into(),
            language: Language::Swift,
            size: content.len() as u64,
            modified_at: 0,
            indexed_at: 0,
            node_count: found.nodes.len() as u32,
            errors: None,
            generated: None,
        };
        t.store
            .write_batch(&StoreBatch {
                nodes: &found.nodes,
                edges: &found.edges,
                references: &found.unresolved_references,
                files: &[record],
            })
            .expect("write");
    }
    t
}

fn pending(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store
        .pending_references_after(0, 100, None)
        .expect("read")
}

fn id_of(ctx: &StoreContext<'_>, name: &str) -> String {
    ctx.get_nodes_by_name(name).first().expect(name).id.clone()
}

#[test]
fn a_read_error_stops_at_the_last_successfully_reported_batch() {
    for fail_after in [0, 1] {
        let t = project();
        let ctx = StoreContext::new(&t.store, t.root());
        let count = pending(&t).len();
        assert!(count > 1);
        let fail = || ctx.keep::<()>(Err(StoreError::ReadOnly));
        if fail_after == 0 {
            fail();
        }
        let mut ticks = vec![];
        let result = resolve_store_references_with_progress(&t.store, &ctx, None, 1, &mut |n| {
            ticks.push(n);
            fail();
        });
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert_eq!(pending(&t).len(), count - fail_after);
        assert_eq!(ticks.len(), fail_after);
        assert!(ctx.take_error().is_none());
    }
}

#[test]
fn prerequisite_writes_invalidate_both_cached_supertype_answers() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    let tool = id_of(&ctx, "MyTool");
    assert!(ctx.get_supertype_nodes(&tool).is_empty());
    assert_eq!(ctx.get_unresolved_supertype_names(&tool), ["ParsableCommand", "Runner"]);
    let out = resolve_store_references_with_progress(&t.store, &ctx, None, 1, &mut |_| {}).unwrap();
    assert_eq!(ctx.get_unresolved_supertype_names(&tool), ["ParsableCommand"]);
    let names: Vec<_> = ctx.get_supertype_nodes(&tool).into_iter().map(|n| n.name).collect();
    assert_eq!(names, ["Runner"]);
    assert_eq!(out.deleted, out.stats.resolved);
    assert_eq!(out.parked, out.stats.unresolved);
    assert!(pending(&t).is_empty());
}
