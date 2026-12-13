use tool_orphans_references::references::code_name_spans;

#[test]
fn only_code_in_the_selected_lines_contributes_places() {
    for (text, language, lines, expected) in [
    ("fn f() {\n    // name\n    let s = \"name\";\n    name(); name2(); x.name;\n}\n", "rust", (1, 5),
        vec![(4, 4, 8), (4, 23, 27)]),
    ("def f():\n    # name\n    s = 'name'\n    name()\n", "python", (1, 4), vec![(4, 4, 8)]),
    ("name\nname\nname\n", "python", (2, 2), vec![(2, 0, 4)]),
    ("let é = name;\n", "rust", (1, 1), vec![(1, 8, 12)]),
    ("x = \"name\" + name\n", "cobol", (1, 1), vec![(1, 13, 17)]),
    ] {
        assert_eq!(code_name_spans(text, language, lines, "name"), expected, "{:?}", (text, language, lines));
    }
}
