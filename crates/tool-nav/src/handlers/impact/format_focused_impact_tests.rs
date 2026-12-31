// codechi:test rit
use std::collections::HashSet;

use super::format_focused_impact::format_focused_impact;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::symbol;

#[test]
fn radii_are_headed_grouped_by_file_and_marked_where_uncertain() {
    let ab = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/a.rs", 2),
    ];
    let dispatch = [
        symbol("d", NodeKind::Function, "dispatch", "src/commands/mod.rs", 31),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
        symbol("h", NodeKind::Function, "help", "src/commands/mod.rs", 90),
    ];
    let none: &[String] = &[];
    let lib: &[String] = &["lib".to_string()];
    // (case, symbol, nodes, prefixes, uncertain ids, expected)
    let cases: Vec<(&str, &str, &[_], Option<&[String]>, &[&str], &str)> = vec![
        (
            "outside only",
            "a",
            &ab,
            Some(none),
            &[],
            "No impact found in the index for \"a\"\n\n## Outside focus (2)\n\n**lib/a.rs:**\na:1, b:2\n",
        ),
        ("empty radius", "a", &[], None, &[], "No impact found in the index for \"a\"\n"),
        (
            "unfocused, grouped by file in first-seen order",
            "dispatch",
            &dispatch,
            None,
            &[],
            "**Impact: \"dispatch\" affects 3 symbols**\n\n**src/commands/mod.rs:**\ndispatch:31, help:90\n\n**src/main.rs:**\nmain:15\n",
        ),
        (
            "a marked entry inside the focus",
            "a",
            &ab,
            Some(lib),
            &["b"],
            "**Impact: \"a\" affects 2 symbols**\n\n**lib/a.rs:**\na:1, b:2 [reached only through uncertain edges]\n",
        ),
        (
            "a marked entry outside the focus",
            "a",
            &ab,
            Some(none),
            &["b"],
            "No impact found in the index for \"a\"\n\n## Outside focus (2)\n\n**lib/a.rs:**\na:1, b:2 [reached only through uncertain edges]\n",
        ),
    ];
    for (case, name, nodes, prefixes, ids, expected) in cases {
        let uncertain: HashSet<String> = ids.iter().map(|id| id.to_string()).collect();
        assert_eq!(format_focused_impact(name, nodes, prefixes, &uncertain), expected, "{case}");
    }
}
