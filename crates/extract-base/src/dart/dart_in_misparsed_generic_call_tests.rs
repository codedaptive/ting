// codechi:test zit
// Fork 4fdda779 languages/dart.ts:255-277: an access that is a misparsed generic call's callee reads no member.
use super::dart_in_misparsed_generic_call::dart_in_misparsed_generic_call;
use super::dart_next_named::dart_next_named;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::dart_prev_named;
use crate::tree_sitter::WalkSource;

/// The verdict for the first accessor selector of `source`, judged with its real parent.
fn verdict(source: &str) -> bool {
    let tree = parse(source);
    let selector = first_of_kind(tree.root_node(), "selector");
    dart_in_misparsed_generic_call(dart_prev_named(selector).unwrap(), dart_next_named(selector), selector.parent(), &WalkSource::utf8(source))
}

#[test]
fn zut_the_callee_of_a_misparsed_generic_call_is_in_it() {
    assert!(verdict("void f(ref) {\n  ref.read<Repo>(repoProvider);\n}\n"));
}

#[test]
fn zut_an_awaited_callee_is_in_it() {
    assert!(verdict("void f(repo, id) async {\n  await repo.load<User>(id);\n}\n"));
}

#[test]
fn zut_a_plain_read_and_a_spaced_comparison_are_not() {
    assert!(!verdict("void f(s) {\n  var a = s.area;\n}\n"));
    assert!(!verdict("void f(s, b) {\n  var a = s.area < b;\n}\n"));
}
