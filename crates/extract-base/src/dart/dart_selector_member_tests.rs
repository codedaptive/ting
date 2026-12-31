// codechi:test zit
// Fork 4fdda779 languages/dart.ts:293-296: the member of a `.m` or `?.m` accessor selector, nothing for `(…)`.
use super::dart_selector_member::dart_selector_member;
use super::parse_dart::{all_of_kind, parse};

fn members(source: &str) -> Vec<Option<String>> {
    let tree = parse(source);
    all_of_kind(tree.root_node(), "selector")
        .into_iter()
        .map(|s| dart_selector_member(s).map(|m| source[m.byte_range()].to_string()))
        .collect()
}

#[test]
fn zut_accessors_name_their_member_and_argument_parts_none() {
    assert_eq!(members("void f(a, b) {\n  a.grow(b?.size);\n}\n"), [Some("grow".to_string()), None, Some("size".to_string())]);
}
