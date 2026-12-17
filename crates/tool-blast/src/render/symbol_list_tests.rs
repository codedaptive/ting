// codechi:test zit
use super::symbol_list::symbol_list;
use crate::test_support::{hit, module};

#[test]
fn modules_list_their_symbols_each_block_ending_blank() {
    let mut q = hit("x", "lib/x.rs");
    q.questionable = true;
    let lines = symbol_list(
        &[
            module("lib", vec![q]),
            module("app", vec![hit("z", "app/z.rs")]),
        ],
        2,
    );
    assert_eq!(
        lines,
        [
            "**lib** — 1 symbol in 1 file",
            "",
            "- `lib/x.rs:L1-L2` — x (calls, depth 1, questionable)",
            "",
            "**app** — 1 symbol in 1 file",
            "",
            "- `app/z.rs:L1-L2` — z (calls, depth 1)",
            "",
        ]
    );
}

#[test]
fn the_cap_falling_inside_a_module_counts_the_rows_not_printed() {
    let first = module(
        "a",
        (0..59).map(|i| hit(&format!("a{i}"), "a/x.rs")).collect(),
    );
    let second = module(
        "b",
        (0..3).map(|i| hit(&format!("b{i}"), "b/x.rs")).collect(),
    );
    let third = module("c", vec![hit("c0", "c/x.rs")]);
    let lines = symbol_list(&[first, second, third], 63);
    let tail: Vec<&str> = lines[lines.len() - 6..]
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(
        tail,
        [
            "**b** — 3 symbols in 1 file",
            "",
            "- `b/x.rs:L1-L2` — b0 (calls, depth 1)",
            "",
            "…3 further symbols not listed.",
            "",
        ]
    );
}
