// codechi:test rit
//! Fork `name-matcher.ts:5347-5358`: a dot before the name is a receiver, a spread's `...` is not.

use super::is_receiver_less_dart_call::is_receiver_less_dart_call;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn receiver_less(line: &str, name: &str, column: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", &format!("void main() {{\n{line}\n}}\n"));
    let mut r = uref("caller", name, EdgeKind::Calls.into(), "main.dart", Language::Dart, 2);
    r.column = column;
    is_receiver_less_dart_call(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn a_call_written_bare_is_receiver_less() {
    assert!(receiver_less("  emit(x);", "emit", 2));
}

#[test]
fn a_chain_link_has_a_receiver() {
    assert!(!receiver_less("  LoginState().withEmail(e).withPassword(p);", "withPassword", 28));
}

#[test]
fn the_column_just_past_the_name_finds_it_too() {
    // `a.emit` at 12 is a chain link; with the column past it (16) the bare `emit` at 2 is not what is read.
    assert!(!receiver_less("  emit(); a.emit(x);", "emit", 16));
}

#[test]
fn without_a_name_at_the_column_the_first_occurrence_is_read() {
    assert!(receiver_less("  emit(); a.emit(x);", "emit", 40));
    assert!(!receiver_less("  a.emit(x); emit();", "emit", 40));
}

#[test]
fn a_spread_is_no_receiver_but_a_cascade_dot_is() {
    assert!(receiver_less("  [...items()];", "items", 6));
    assert!(!receiver_less("  a....items();", "items", 7));
    assert!(!receiver_less("  a..items();", "items", 5));
}

#[test]
fn an_unreadable_line_or_a_missing_name_is_receiver_less() {
    assert!(receiver_less("  other();", "emit", 2));
    let ctx = MemoryContext::default();
    let r = uref("caller", "emit", EdgeKind::Calls.into(), "main.dart", Language::Dart, 2);
    assert!(is_receiver_less_dart_call(&r, &ctx, &ExactNameMemo::default()));
}
