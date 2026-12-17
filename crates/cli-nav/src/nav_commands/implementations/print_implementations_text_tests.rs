// codechi:test rit
//! Text output (fork 4fdda779 src/bin/codegraph.ts:2984-2998).

use super::{print_implementations_text, CollectedImplementations, ImplementationRow, ImplementationsAnswer};
use super::collect_implementations_tests::node;
use ::cli_support::UNICODE_GLYPHS;
use ::graph::graph::type_hierarchy::HierarchyRelation;
use ::shared::Language;

fn answer(depth: u32, rows: Vec<ImplementationRow>, bounded: bool, note: Option<String>) -> ImplementationsAnswer<'static> {
    ImplementationsAnswer { symbol: "Root", depth, file: None, filtered_out: false, note,
        collected: vec![CollectedImplementations { group: vec![node("Root", "root.ts", Language::Typescript, 1)], rows, direct_subtypes: 1, bounded }] }
}

fn render(answer: &ImplementationsAnswer<'_>) -> String {
    let mut out = Vec::new();
    print_implementations_text(answer, &UNICODE_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn zut_direct_header_and_empty_rows() {
    assert_eq!(render(&answer(1, vec![], false, None)),
        "\nImplementations of class Root (typescript) — root.ts:1 — 1 direct:\n\n  (none in the index)\n\n");
}

#[test]
fn zut_deeper_header_rows_via_and_tags() {
    let rows = vec![
        ImplementationRow { node: node("Child", "c.ts", Language::Typescript, 3), relation: HierarchyRelation::Implements, depth: 1, via: None, test: true, synthesized: true },
        ImplementationRow { node: node("Grand", "d.ts", Language::Typescript, 4), relation: HierarchyRelation::Extends, depth: 2, via: Some("Child".into()), test: false, synthesized: false },
    ];
    assert_eq!(render(&answer(2, rows, false, None)), concat!(
        "\nImplementations of class Root (typescript) — root.ts:1 — 1 direct, 2 within 2 levels:\n\n",
        "  class     Child  implements  c.ts:3  [test] [synthesized]\n",
        "    class     Grand  extends Child  d.ts:4\n\n",
    ));
}

#[test]
fn zut_note_and_bounded_walk_are_printed() {
    assert_eq!(render(&answer(1, vec![], true, Some("no match".into()))), concat!(
        "⚠ no match\n",
        "\nImplementations of class Root (typescript) — root.ts:1 — 1 direct:\n\n",
        "  (none in the index)\n",
        "\n  …the walk stops at 400 subtypes or 6 levels; more exist.\n\n",
    ));
}
