use tool_orphans_references::references::name_span;

#[test]
fn name_spans_respect_identifiers_offsets_and_utf16() {
    for (line, name, from, expected) in [
    ("a::b::name()", "name", 0, Some((6, 10))),
    ("obj.name(x)", "name", 0, Some((4, 8))),
    ("let é = name;", "name", 0, Some((8, 12))),
    ("rename(name)", "name", 0, Some((7, 11))),
    ("other()", "name", 0, None),
    ("name + name", "name", 1, Some((7, 11))),
    ] {
        assert_eq!(name_span(line, name, from), expected, "{:?}", (line, name, from));
    }
}
