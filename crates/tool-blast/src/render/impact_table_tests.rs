// codechi:test zit
use super::impact_table::impact_table;
use crate::blast::AreaTests;
use crate::test_support::{area, hit, module, report};

#[test]
fn header_and_one_row_per_module() {
    let mut r = report();
    let mut core = area("core", AreaTests::Na);
    core.files = vec!["src/a.rs".into()];
    r.areas = vec![core];
    let mut q = hit("x", "lib/x.rs");
    q.questionable = true;
    let mut lib = module("lib", vec![q, hit("y", "lib/y.rs")]);
    lib.from = vec!["src/a.rs".into(), "src/b.rs".into(), "src/c.rs".into()];
    let mut app = module("app", vec![hit("z", "app/z.rs")]);
    app.from = vec!["src/b.rs".into()];
    let alone = module("alone", vec![]);
    r.modules = vec![lib, app, alone];
    assert_eq!(
        impact_table(&r),
        [
            "| Can be affected | Symbols | Nearest hop | Reached from |",
            "| --- | --: | --- | --- |",
            "| lib | 2 | `lib/x.rs:L1-L2` x — calls, depth 1, questionable | core, src/b.rs +1 |",
            "| app | 1 | `app/z.rs:L1-L2` z — calls, depth 1 | src/b.rs |",
            "| alone | 0 | — | — |",
        ]
    );
}

#[test]
fn modules_past_six_fold_into_one_row_naming_three() {
    let mut r = report();
    r.modules = (0..10)
        .map(|i| module(&format!("m{i}"), vec![hit("s", "m/s.rs")]))
        .collect();
    let rows = impact_table(&r);
    assert_eq!(rows.len(), 9);
    assert_eq!(
        rows[8],
        "| _4 smaller areas_ | 4 | m6, m7, m8, … | see below |"
    );
}
