//! `resolve_store_references_in_files_with_progress` over a real store (`support::pending_index`): small TypeScript
//! and Swift projects extracted into a temp-folder store with every reference pending, then resolved for a set of
//! files. Checked against the entry point's contract (its doc): only the named files' references are tried; the
//! prerequisite phase runs before the calls, so a call stored before the `extends` it depends on still binds in the
//! same run; progress is the references tried so far after each batch, both phases together; empty `files` writes
//! nothing; a store error stops the run after the batches before it were persisted. Joins the store driver, the
//! store's in-files read and writes, `StoreContext` and the resolvers.

use ::resolve_store_driver::resolve_store_references_in_files_with_progress;
use ::resolve_store_results::StoreResolution;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use graph_api::GraphError;

use crate::support::pending_index::PendingIndex;

const LIB: &str = "export class Base {\n  greet(): void {}\n}\nexport function helper(): void {}\n";
const A: &str = "import { Base, helper } from './lib';\nexport class Child extends Base {\n  run(): void {\n    helper();\n    this.greet();\n  }\n}\n";
const B: &str = "import { helper } from './lib';\nexport function other(): void {\n  helper();\n}\n";

/// lib.ts holds no reference; a.ts four prerequisites and two calls; b.ts two prerequisites and one call.
fn typescript() -> PendingIndex {
    let p = PendingIndex::new(&[("src/lib.ts", LIB), ("src/a.ts", A), ("src/b.ts", B)]);
    assert_eq!(
        p.pending_names("src/a.ts"),
        ["imports ./lib", "imports Base", "imports helper", "extends Base", "calls helper", "calls greet"]
    );
    assert_eq!(p.pending_names("src/b.ts"), ["imports ./lib", "imports helper", "calls helper"]);
    p
}

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

/// An extension of `Child` written first, so its two `greet` calls are stored before Child's own file; `child` is
/// that file's text. Base and Other each declare `greet`, so a bare name match cannot answer the calls.
fn swift(child: &str) -> PendingIndex {
    PendingIndex::new(&[
        ("Sources/A.swift", "extension Child {\n    func run() {\n        self.greet()\n        greet()\n    }\n}\n"),
        ("Sources/Child.swift", child),
        ("Sources/Base.swift", "class Base {\n    func greet() {}\n}\n"),
        ("Sources/Other.swift", "class Other {\n    func greet() {}\n}\n"),
    ])
}

/// The extension's and Child's files resolved one reference per batch.
fn resolve_swift(p: &PendingIndex) -> StoreResolution {
    let ctx = StoreContext::new(&p.store, p.root.clone());
    let named = files(&["Sources/A.swift", "Sources/Child.swift"]);
    resolve_store_references_in_files_with_progress(&resolve_store_parallel::store_writer(&p.store), &ctx, None, &named, 1, &mut |_| {}).expect("resolve")
}

#[test]
fn rit_a_store_error_stops_the_run_after_the_batches_before_it_were_persisted() {
    let p = typescript();
    let ctx = StoreContext::new(&p.store, p.root.clone());
    let imports = JsImportResolver::new();
    let mut reports = Vec::new();
    // After the first batch is persisted, a store read fails inside the context; the next batch must stop on it.
    let result = resolve_store_references_in_files_with_progress(
        &resolve_store_parallel::store_writer(&p.store),
        &ctx,
        Some(&imports),
        &files(&["src/a.ts"]),
        2,
        &mut |n| {
            reports.push(n);
            let _: Vec<String> = ctx.errors.keep(Err(GraphError::ReadOnly));
        },
    );
    assert!(matches!(result, Err(GraphError::ReadOnly)), "{result:?}");
    assert_eq!(reports, [2], "one batch persisted and reported");
    // The first batch, `imports ./lib` and `imports Base`, stays written; the rest stays pending.
    assert_eq!(p.pending_names("src/a.ts"), ["imports helper", "extends Base", "calls helper", "calls greet"]);
    assert!(p.edges_from("a.ts").contains(&"imports a.ts -> Base in src/lib.ts".to_string()));
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_only_the_named_files_references_are_tried", || {
        let p = typescript();
        let b_before = p.pending_in("src/b.ts");
        let ctx = StoreContext::new(&p.store, p.root.clone());
        let imports = JsImportResolver::new();
        let out = resolve_store_references_in_files_with_progress(
            &resolve_store_parallel::store_writer(&p.store),
            &ctx,
            Some(&imports),
            &files(&["src/a.ts"]),
            10,
            &mut |_| {},
        )
        .expect("resolve");
        assert_eq!((out.stats.total, out.stats.resolved, out.deleted, out.parked), (6, 6, 6, 0));
        assert!(p.pending_in("src/a.ts").is_empty(), "every a.ts reference resolved or parked");
        assert_eq!(p.pending_in("src/b.ts"), b_before, "b.ts's references stay pending, untouched");
        assert_eq!(p.edges_from("run"), ["calls run -> greet in src/lib.ts", "calls run -> helper in src/lib.ts"]);
        assert!(p.edges_from("other").is_empty(), "b.ts's call is not bound");
        // The counts are the whole store's: b.ts's three references are still pending.
        assert_eq!(out.counts.pending_references, 3);
    }),
    ("rit_without_an_extends_the_extensions_calls_do_not_bind", || {
        let p = swift("class Child {}\n");
        let out = resolve_swift(&p);
        assert_eq!((out.stats.total, out.stats.unresolved), (2, 2));
        assert!(p.edges_from("run").is_empty());
    }),
    ("rit_a_call_stored_before_its_extends_binds_through_it_in_the_same_run", || {
        let p = swift("class Child: Base {}\n");
        let calls: Vec<i64> = p.pending_in("Sources/A.swift").iter().filter_map(|r| r.row_id).collect();
        let extends: Vec<i64> = p.pending_in("Sources/Child.swift").iter().filter_map(|r| r.row_id).collect();
        assert_eq!((calls.len(), extends.len()), (2, 1));
        assert!(calls.iter().all(|c| *c < extends[0]), "the calls are stored before the extends");
        let out = resolve_swift(&p);
        assert_eq!((out.stats.total, out.stats.resolved, out.stats.unresolved), (3, 3, 0));
        assert!(p.edges_from("Child").contains(&"extends Child -> Base in Sources/Base.swift".to_string()));
        assert_eq!(
            p.edges_from("run"),
            ["calls run -> greet in Sources/Base.swift", "calls run -> greet in Sources/Base.swift"]
        );
    }),
    ("rit_progress_reports_the_references_tried_so_far_after_each_batch", || {
        let p = typescript();
        let ctx = StoreContext::new(&p.store, p.root.clone());
        let imports = JsImportResolver::new();
        let mut reports = Vec::new();
        let out = resolve_store_references_in_files_with_progress(
            &resolve_store_parallel::store_writer(&p.store),
            &ctx,
            Some(&imports),
            &files(&["src/a.ts", "src/b.ts"]),
            2,
            &mut |n| reports.push(n),
        )
        .expect("resolve");
        // Six prerequisites in batches of 2, 2 and 2; then three calls in batches of 2 and 1, counted on.
        assert_eq!(reports, [2, 4, 6, 8, 9]);
        assert_eq!(out.stats.total, 9);
    }),
    ("rit_empty_files_tries_nothing_and_writes_nothing", || {
        let p = typescript();
        let before = p.store.counts().expect("counts");
        let a_before = p.pending_in("src/a.ts");
        let ctx = StoreContext::new(&p.store, p.root.clone());
        let imports = JsImportResolver::new();
        let mut reports = Vec::new();
        let out = resolve_store_references_in_files_with_progress(&resolve_store_parallel::store_writer(&p.store), &ctx, Some(&imports), &[], 2, &mut |n| {
            reports.push(n)
        })
        .expect("resolve");
        assert!(reports.is_empty(), "no batch, no report");
        assert_eq!(out, StoreResolution { counts: before.clone(), ..StoreResolution::default() });
        assert_eq!(p.store.counts().expect("counts"), before);
        assert_eq!(p.pending_in("src/a.ts"), a_before);
        assert!(p.edges_from("run").is_empty());
    }),
];
