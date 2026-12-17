// codechi:test rit
use super::segment_owners::segment_owners;
use super::span::Span;
use crate::test_support::node;
use std::collections::BTreeSet;
use tool_support::queries_shared::LineRange;

fn span(id: &str, start: u32, end: u32) -> Span {
    Span {
        node: node(id, "a.rs", "function", ""),
        start,
        end,
    }
}
fn owners(spans: Vec<Span>, start: u32, end: u32, aside: &[u32]) -> (Vec<String>, bool) {
    let aside: BTreeSet<u32> = aside.iter().copied().collect();
    let got = segment_owners(
        spans,
        &LineRange {
            start,
            end,
            deletion: false,
        },
        &aside,
    );
    (got.symbols.into_iter().map(|n| n.id).collect(), got.file)
}

#[test]
fn each_segment_belongs_to_its_innermost_symbol() {
    let (ids, file) = owners(vec![span("method", 3, 5), span("class", 1, 9)], 2, 4, &[]);
    assert_eq!(ids, ["class", "method"]);
    assert!(!file);
}

#[test]
fn a_line_outside_every_symbol_seeds_the_file() {
    let (ids, file) = owners(vec![span("method", 3, 5)], 1, 3, &[]);
    assert_eq!(ids, ["method"]);
    assert!(file);
}

#[test]
fn set_aside_lines_seed_nothing() {
    let (ids, file) = owners(vec![span("method", 3, 5)], 2, 3, &[2]);
    assert_eq!(ids, ["method"]);
    assert!(!file);
}
