// codechi:test zit
// Fork 4fdda779 languages/dart.ts:279-306: a member read through a plain-name receiver, placed on the member.
use super::dart_member_read::dart_member_read;
use super::parse_dart::{all_of_kind, parse};
use crate::tree_sitter::WalkSource;

/// Each member read of `source` as (name, column of its syntax), judged with each selector's real parent.
fn reads(source: &str) -> Vec<(String, usize)> {
    let tree = parse(source);
    all_of_kind(tree.root_node(), "selector")
        .into_iter()
        .filter_map(|s| dart_member_read(s, s.parent(), &WalkSource::utf8(source)))
        .map(|(name, at)| (name, at.start_position().column))
        .collect()
}

#[test]
fn zut_plain_and_conditional_reads_are_placed_on_the_member() {
    assert_eq!(reads("void f(s, t) {\n  var a = s.area;\n  var b = t?.label;\n}\n"), [("s.area".to_string(), 12), ("t.label".to_string(), 13)]);
}

#[test]
fn zut_a_called_member_is_no_read() {
    assert_eq!(reads("void f(x) {\n  x.grow();\n}\n"), []);
}

#[test]
fn zut_a_misparsed_generic_call_is_no_read() {
    assert_eq!(reads("void f(ref) {\n  ref.read<Repo>(repoProvider);\n}\n"), []);
}

#[test]
fn zut_a_read_off_a_call_has_no_plain_receiver() {
    assert_eq!(reads("void f(x) {\n  var a = x.make().size;\n}\n"), []);
}
