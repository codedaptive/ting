// codechi:test rit
//! Fork `name-matcher.ts:5365-5368`: a Dart call by a plain name, written after a receiver's dot.

use super::is_dart_chain_link::is_dart_chain_link;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const CHAIN: &str = "  LoginState().withEmail(e).withPassword(p);";

fn chain_link(line: &str, name: &str, kind: EdgeKind, language: Language) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", &format!("void main() {{\n{line}\n}}\n"));
    let mut r = uref("caller", name, kind.into(), "main.dart", Language::Dart, 2);
    r.language = language;
    r.column = u32::try_from(line.find(name).map_or(0, |at| at + name.len())).unwrap();
    is_dart_chain_link(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn zit_a_dart_call_after_a_dot_is_a_chain_link() {
    assert!(chain_link(CHAIN, "withPassword", EdgeKind::Calls, Language::Dart));
}

#[test]
fn zit_a_dart_call_written_bare_is_not() {
    assert!(!chain_link("  withPassword(p);", "withPassword", EdgeKind::Calls, Language::Dart));
}

#[test]
fn zit_a_spread_call_is_not() {
    assert!(!chain_link("  ...items()", "items", EdgeKind::Calls, Language::Dart));
}

#[test]
fn zit_a_reference_is_not() {
    assert!(!chain_link(CHAIN, "withPassword", EdgeKind::References, Language::Dart));
}

#[test]
fn zit_another_language_is_not() {
    assert!(!chain_link(CHAIN, "withPassword", EdgeKind::Calls, Language::Typescript));
}

#[test]
fn zit_a_dotted_name_is_not() {
    assert!(!chain_link("  a.b.c();", "b.c", EdgeKind::Calls, Language::Dart));
}
