// codechi:test rit
//! Impact section spans and file grouping (`codegraph.ts:2828-2847` at `4fdda779`), with entries reached only through
//! uncertain edges marked after their location (SPEC-ting-server rule 49), and the empty-radius line (rule 47).

use super::print_graph_text_tests::{entry, node};
use super::{print_impact_text, CollectedDefinition, GraphAnswer};
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};

#[test]
fn color_impact_paints_file_kind_and_location() {
    let g = Glyphs { colors: ANSI_COLORS, ..G };
    let mut radius = entry(vec![node("t", "function", "t.ts", 1)], vec![node("t", "function", "t.ts", 1), node("F", "file", "t.ts", 0)], vec![]);
    radius.uncertain.insert("F".into());
    let answer = GraphAnswer { command: "impact", symbol: "t", file: None, filtered_out: false, note: None, collected: vec![radius], union: CollectedDefinition::default(), number: 2.0 };
    let mut out = Vec::new();
    print_impact_text(&answer, &answer.collected[0], false, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "\x1b[1m\nImpact of changing \"t\" — 2 affected symbols:\n\x1b[0m\n\x1b[2mfunction t (typescript) — t.ts:1\x1b[0m\n\x1b[36mt.ts\x1b[0m\n  \x1b[2mfunction    \x1b[0mt\x1b[2m:1\x1b[0m\n  \x1b[2mfile        \x1b[0mF\x1b[2m [reached only through uncertain edges]\x1b[0m\n\n");
}

#[test]
fn impact_groups_each_radius_by_file_in_first_seen_order() {
    let mut radius = entry(
        vec![node("t", "function", "t.ts", 1)],
        vec![node("t", "function", "t.ts", 1), node("a", "method", "a.ts", 2), node("t3", "variable", "t.ts", 3), node("F", "file", "a.ts", 0)],
        vec![],
    );
    radius.uncertain.insert("t3".into());
    let answer = GraphAnswer { command: "impact", symbol: "t", file: None, filtered_out: false, note: None, collected: vec![radius], union: CollectedDefinition::default(), number: 2.0 };
    let mut out = Vec::new();
    print_impact_text(&answer, &answer.collected[0], false, &G, &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "\nImpact of changing \"t\" — 4 affected symbols:\n\nfunction t (typescript) — t.ts:1\n\
         t.ts\n  function    t:1\n  variable    t3:3 [reached only through uncertain edges]\n\n\
         a.ts\n  method      a:2\n  file        F\n\n"
    );
}

#[test]
fn an_empty_radius_says_it_searched_the_index() {
    // SPEC-ting-server rule 47: an empty answer says what was searched, never what exists.
    let rows = [
        (false, "\nImpact of changing \"t\" — 0 affected symbols:\n\nfunction t (typescript) — t.ts:1\nℹ No impact found in the index for \"t\"\n"),
        (true, "\nfunction t (typescript) — t.ts:1 — 0 affected symbols:\n\n  (no impact found in the index)\n"),
    ];
    for (ambiguous, want) in rows {
        let empty = entry(vec![node("t", "function", "t.ts", 1)], vec![], vec![]);
        let answer = GraphAnswer { command: "impact", symbol: "t", file: None, filtered_out: false, note: None, collected: vec![empty], union: CollectedDefinition::default(), number: 2.0 };
        let mut out = Vec::new();
        print_impact_text(&answer, &answer.collected[0], ambiguous, &G, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), want, "ambiguous: {ambiguous}");
    }
}
