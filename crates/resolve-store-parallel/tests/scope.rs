mod support;

use resolve_base::store_context::StoreContext;
use support::project;
use resolve_store_driver::resolve_store_references_in_files_with_progress;

#[test]
fn scoped_resolution_persists_only_selected_files_and_reports_after_each_batch() {
    let t = project(51);
    let ctx = StoreContext::new(&t.store, t.root());
    let mut progress = Vec::new();
    let mut run = |files: &[String]| {
        resolve_store_references_in_files_with_progress(
            &t.store, &ctx, None, files, 101, &mut |n| progress.push(n),
        ).unwrap()
    };
    assert_eq!(run(&[]).stats.total, 0);
    let result = run(&["a.ts".into()]);
    assert_eq!(progress, [100, 101, 102]);
    assert_eq!((result.stats.total, result.deleted, result.parked), (102, 51, 51));
    assert_eq!(result.counts, t.store.counts().unwrap());
    let pending = t.store.pending_references_after(0, 500, None).unwrap();
    assert_eq!(pending.len(), 102);
    assert!(pending.iter().all(|r| r.file_path.as_deref() == Some("b.ts")));
}
