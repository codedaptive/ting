use index_resolution::resolve_scoped_step;
use index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use repo_state::git::{temp_dir, test_dir::TestDir};
use store::Store;

fn write(root: &std::path::Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// a.ts and b.ts each import `helper` from u.ts and call it, built with resolution off: three pending references
/// in each (the module, the imported name, the call), none in u.ts.
fn pending(name: &str) -> (TestDir, Store, IndexResult) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    let caller = |f: &str| format!("import {{ helper }} from './u';\nexport function {f}() {{\n  helper();\n}}\n");
    write(&root, "a.ts", &caller("runA"));
    write(&root, "b.ts", &caller("runB"));
    write(&root, "u.ts", "export function helper() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();

    let bundles =
        ["a.ts", "b.ts", "u.ts"].map(|path| index_extract::extract_one(&root, path, &Default::default(), 1, &[]));
    index_extract::write_bundles(&store, &bundles).unwrap();
    let result = index_types::new_index_result(3, 0.0);
    assert_eq!((left(&store, "a.ts"), left(&store, "b.ts"), left(&store, "u.ts")), (3, 3, 0));
    (dir.subdir("project"), store, result)
}

/// How many references of `file` are still pending.
fn left(store: &Store, file: &str) -> usize {
    store.pending_references_in_files_after(&[file.to_string()], 0, 100, None).unwrap().len()
}

#[test]
fn the_resolution_scope_distinguishes_all_no_and_named_files() {
    let named = ["a.ts".to_string()];
    for (scope, count, pending_a, pending_b) in
        [(Some(named.as_slice()), 3, 0, 3), (Some(&[]), 0, 3, 3), (None, 6, 0, 0)]
    {
        let (root, store, mut result) = pending("scoped-step");
        let before = result.edges_created;
        let options = IndexOptions { resolve_workers: Some(2), ..IndexOptions::default() };
        let outcome = resolve_scoped_step(&store, &root, &options, &mut result, &mut |_| {}, scope);
        let ResolutionOutcome::Ran(run) = outcome else { panic!("did not run for {scope:?}: {outcome:?}") };
        assert_eq!(run.stats.total, count, "{scope:?}");
        assert_eq!((left(&store, "a.ts"), left(&store, "b.ts")), (pending_a, pending_b), "{scope:?}");
        assert_eq!(result.edges_created - before, count, "{scope:?}");
    }
}

#[test]
fn rit_a_store_error_is_a_failed_resolution_not_an_empty_one() {
    let (root, writer, mut result) = pending("resolve-step-fails");
    let pending = writer.counts().unwrap().pending_references;
    let reader = Store::open_reader(writer.path()).unwrap();
    let outcome = index_resolution::resolve_step(&reader, &root, &IndexOptions::default(), &mut result, &mut |_| {});
    let ResolutionOutcome::Failed { error } = outcome else {
        panic!("{outcome:?}")
    };
    assert!(error.contains("opened for reading"), "{error}");
    assert_eq!(writer.counts().unwrap().pending_references, pending, "nothing was resolved away");
}
