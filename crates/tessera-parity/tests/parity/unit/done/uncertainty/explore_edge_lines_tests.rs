use crate::done::uncertainty::{explore_edge_lines, EdgeLine};

fn edge(line: usize, flow: bool, kind: &str, source: &str, target: &str, text: &str) -> EdgeLine {
    EdgeLine {
        line,
        flow,
        kind: kind.into(),
        source: source.into(),
        target: target.into(),
        text: text.into(),
    }
}

/// The shapes are explore's (SPEC-ting-server rule 49): a Relationships line `- a → b [name only]`, a Flow
/// arrow `   ↓ calls [low confidence 0.7]` between numbered steps.
fn zut_explore_edge_lines() {
    let relationships = "**Exploration: q**\n\n**Relationships**\n\n**calls:**\n- a → b [name only] [low confidence 0.7]\n\
        - c → d\n- ... and 3 more\n\n**references:**\n- e → F\n\n**Source Code**\n\n- g → h\n--- exit 0 ---\n";
    let flow = "**Flow (call path among the symbols you queried)**\n\n1. run (a.swift:3)\n   ↓ calls (when x) [name only]\n\
        2. save (b.swift:9)\n   ↓ calls\n3. write (b.swift:20)\n\n**Relationships**\n";
    let first_arrow = "**Flow (call path among the symbols you queried)**\n   ↓ calls\n1. run (a.swift:3)\n";
    for (case, text, want) in [
        (
            "relationships under their groups; the more line and lines after the section are not edges",
            relationships,
            vec![
                edge(6, false, "calls", "a", "b", "- a → b [name only] [low confidence 0.7]"),
                edge(7, false, "calls", "c", "d", "- c → d"),
                edge(11, false, "references", "e", "F", "- e → F"),
            ],
        ),
        (
            "flow arrows run from the step above to the step below",
            flow,
            vec![
                edge(4, true, "calls", "run", "save", "   ↓ calls (when x) [name only]"),
                edge(6, true, "calls", "save", "write", "   ↓ calls"),
            ],
        ),
        ("an arrow above the first step runs from it to itself", first_arrow, vec![edge(2, true, "calls", "run", "run", "   ↓ calls")]),
        ("no edge lines", "**Exploration: q**\n--- exit 0 ---\n", vec![]),
    ] {
        assert_eq!(explore_edge_lines(text), want, "{case}");
    }
}

case_table! {
    zut_explore_edge_lines,
}
