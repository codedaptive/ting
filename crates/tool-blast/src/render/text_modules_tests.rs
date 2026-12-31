// codechi:test zit
use super::text_modules::text_modules;
use crate::test_support::{hit, module};

#[test]
fn each_module_is_a_header_its_dependents_and_a_blank_line() {
    let mut q = hit("x", "lib/x.rs");
    q.questionable = true;
    let mut deep = hit("y", "lib/y.rs");
    deep.depth = 2;
    deep.relation = "imports".into();
    let lines = text_modules(&[
        module("lib", vec![q, deep]),
        module("app", vec![hit("z", "app/z.rs")]),
    ]);
    assert_eq!(
        lines,
        [
            "lib — 2 symbols in 2 files",
            "  calls ← x (lib/x.rs:L1-L2) [depth 1] [questionable]",
            "  imports ← y (lib/y.rs:L1-L2) [depth 2]",
            "",
            "app — 1 symbol in 1 file",
            "  calls ← z (app/z.rs:L1-L2) [depth 1]",
            "",
        ]
    );
}

#[test]
fn twenty_seven_symbols_list_twenty_five_and_count_the_rest() {
    let lines = text_modules(&[module(
        "lib",
        (0..27).map(|i| hit(&format!("s{i}"), "lib/a.rs")).collect(),
    )]);
    assert_eq!(lines.len(), 28);
    assert_eq!(lines[25], "  calls ← s24 (lib/a.rs:L1-L2) [depth 1]");
    assert_eq!(lines[26], "  …2 more symbols");
    assert_eq!(lines[27], "");
}
