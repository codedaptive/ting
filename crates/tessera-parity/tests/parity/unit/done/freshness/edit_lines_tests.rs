use crate::done::freshness::edit_lines;

fn zut_edit_lines() {
    for (name, text, expected) in [
        (
            "explore: the marker on a source line and the edge in its relationships",
            "**calls:**\n- parityEditProbe → removeState\n385\tfunc parityEditProbe() {\n387\t    return \"parity-edit-marker\"\n--- exit 0 ---\n",
            (Some(4), Some(2)),
        ),
        (
            "node: the marker and the Calls trail naming the callee",
            "387\t    return \"parity-edit-marker\"\n**Calls →** removeState (a.swift:135)\n--- exit 0 ---\n",
            (Some(1), Some(2)),
        ),
        ("neither", "Symbol \"parityEditProbe\" not found in the codebase\n--- exit 0 ---\n", (None, None)),
        (
            "the marker outside a source line, and an edge inside one, count as neither",
            "a note on parity-edit-marker\n12\t// parityEditProbe → removeState\n--- exit 0 ---\n",
            (None, None),
        ),
        (
            "a trail naming another callee is no edge",
            "**Calls →** loadState (a.swift:90)\n--- exit 0 ---\n",
            (None, None),
        ),
        (
            "stderr is not read",
            "Index: 4e076e8 write 1\n--- stderr ---\n387\t    return \"parity-edit-marker\"\n--- exit 0 ---\n",
            (None, None),
        ),
    ] {
        assert_eq!(edit_lines(text, "parityEditProbe", "removeState", "parity-edit-marker"), expected, "{name}");
    }
}

case_table! {
    zut_edit_lines,
}
