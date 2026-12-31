// codechi:test zit
use crate::support::cold_index::ColdIndex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;

#[test]
fn zit_files_with_failed_imports_context_contract() {
    let index = ColdIndex::with_source(
        &[
            (
                "src/use.ts",
                "import { x as y } from './x';\nexport function run() { y(); }\n",
            ),
            ("app.py", "from a import x as y\ndef run():\n    y()\n"),
            ("src/present.ts", "export function z() {}\n"),
            (
                "src/resolved.ts",
                "import { z } from './present';\nexport function run() { z(); }\n",
            ),
        ],
        &[],
        1,
        10_000,
        None,
    );
    let (store, cold, root, _) = index.store_and_failed_context(10_000);
    let _scope = ::store::FileReads::test_scope(&store).unwrap();
    let stored = StoreContext::new(&store, root);
    let rows: &[(&[&str], &[&str])] = &[
        (&["x"], &["src/use.ts"]),
        (&["a"], &["app.py"]),
        (&["y"], &["app.py", "src/use.ts"]),
        (&["present", "z"], &[]),
        (&["a", "x"], &["app.py", "src/use.ts"]),
    ];
    let mut failures = Vec::new();
    for (tails, expected) in rows {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let store_files = stored.files_with_failed_imports(tails);
            let cold_files = cold.files_with_failed_imports(tails);
            assert_eq!(store_files, *expected, "store tails {tails:?}");
            assert_eq!(cold_files, *expected, "cold tails {tails:?}");
            assert_eq!(store_files, cold_files, "context parity for {tails:?}");
        }))
        .is_err()
        {
            failures.push(*tails);
        }
    }
    assert!(failures.is_empty(), "failed tails: {failures:?}");
    let importing: &[(&str, &[&str])] = &[
        ("src/present.ts", &["src/resolved.ts"]),
        ("src/resolved.ts", &[]),
        ("src/missing.ts", &[]),
    ];
    for (file, expected) in importing {
        assert_eq!(
            stored.files_importing(file),
            *expected,
            "store importers of {file}"
        );
        assert_eq!(
            cold.files_importing(file),
            *expected,
            "cold importers of {file}"
        );
    }
}
