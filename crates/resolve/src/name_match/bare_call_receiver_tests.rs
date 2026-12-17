// codechi:test rit
//! Receiver recovery from the call site (fork `name-matcher.ts:4325-4357`).

use super::bare_call_receiver::bare_call_receiver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn receiver(source: &str, name: &str, kind: EdgeKind) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/A/Test.swift", source);
    let mut r = uref("caller", name, kind.into(), "Sources/A/Test.swift", Language::Swift, 1);
    r.column = 4;
    bare_call_receiver(&r, &ctx).map(|written| written.receiver)
}

#[test]
fn zut_bare_call_has_no_receiver() {
    assert_eq!(receiver("    register()", "register", EdgeKind::Calls), None);
}

#[test]
fn zut_lowercase_self_is_self() {
    assert_eq!(receiver("    self.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn zut_uppercase_self_is_self() {
    assert_eq!(receiver("    Self.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn zut_super_is_self() {
    assert_eq!(receiver("    super.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn zut_super_constructor_is_self() {
    assert_eq!(receiver("    super(x).m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn zut_chained_receiver_is_returned() {
    assert_eq!(receiver("    BGTaskScheduler.shared.register()", "register", EdgeKind::Calls).as_deref(), Some("BGTaskScheduler.shared"));
}

#[test]
fn zut_receiver_continued_on_next_line_is_found() {
    assert_eq!(receiver("    foo\n    .register(x)", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn zut_non_call_reference_has_no_receiver() {
    assert_eq!(receiver("    self.m()", "m", EdgeKind::References), None);
}

#[test]
fn zut_optional_chain_is_a_receiver() {
    assert_eq!(receiver("    foo?.register()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn zut_generic_angle_arguments_allow_a_call() {
    assert_eq!(receiver("    foo.register<Int>()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn zut_generic_bracket_arguments_allow_a_closure_call() {
    assert_eq!(receiver("    foo.register[T] { x }", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn zut_a_name_inside_a_longer_identifier_is_not_a_call() {
    assert_eq!(receiver("    foo.preregister()", "register", EdgeKind::Calls), None);
}

#[test]
fn zut_a_dollar_prefix_is_part_of_the_identifier() {
    assert_eq!(receiver("    foo.$register()", "register", EdgeKind::Calls), None);
}

#[test]
fn zut_a_non_identifier_reference_is_not_examined() {
    assert_eq!(receiver("    foo.register()", "foo.register", EdgeKind::Calls), None);
}

#[test]
fn zut_a_name_without_a_call_is_not_found() {
    assert_eq!(receiver("    foo.register", "register", EdgeKind::Calls), None);
}

#[test]
fn zut_long_receiver_keeps_only_its_last_forty_characters() {
    assert_eq!(receiver("    abcdefghij0123456789012345678901234567890123456789.register()", "register", EdgeKind::Calls).as_deref(), Some("0123456789012345678901234567890123456789"));
}

#[test]
fn zut_finds_a_call_seven_lines_after_the_reference() {
    assert_eq!(receiver("    foo\n\n\n\n\n\n\n.register()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn zut_ignores_a_call_eight_lines_after_the_reference() {
    assert_eq!(receiver("    foo\n\n\n\n\n\n\n\n.register()", "register", EdgeKind::Calls), None);
}

fn written(source: &str, language: Language) -> Option<super::written_receiver::WrittenReceiver> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", source);
    let r = ::resolve_base::types::UnresolvedRef {
        from_node_id: "caller".into(), reference_name: "register".into(),
        reference_kind: EdgeKind::Calls.into(), line: 1, column: 0, file_path: "a.js".into(),
        language, candidates: None, row_id: None, name_tail: None,
    };
    bare_call_receiver(&r, &ctx)
}

#[test]
fn zut_this_field_link() {
    assert_eq!(written("this.a.register()", Language::Typescript).unwrap().links, ["a"]);
}

#[test]
fn zut_this_private_field_link() {
    assert_eq!(written("this.#a.register()", Language::Typescript).unwrap().links, ["#a"]);
}

#[test]
fn zut_this_optional_two_links() {
    assert_eq!(written("this?.a.b.register()", Language::Typescript).unwrap().links, ["a", "b"]);
}

#[test]
fn zut_other_receiver_has_no_links() {
    assert!(written("foo.register()", Language::Typescript).unwrap().links.is_empty());
}

#[test]
fn zut_swift_self_receiver() {
    assert_eq!(written("self.register()", Language::Swift).unwrap().receiver, "self");
}

mod integration {
    use super::*;

    #[test]
    fn zit_pin_regex_once_call_names_are_escaped_and_distinct() {
        assert_eq!(receiver("    wrong.mAx(); right.m$x()", "m$x", EdgeKind::Calls).as_deref(), Some("wrong.mAx(); right"));
        assert_eq!(receiver("    left.first()", "first", EdgeKind::Calls).as_deref(), Some("left"));
        assert_eq!(receiver("    right.second()", "second", EdgeKind::Calls).as_deref(), Some("right"));
    }

    #[test]
    fn zit_pin_regex_once_receiver_boundaries_and_links() {
        assert_eq!(written("myself.register()", Language::Swift).unwrap().receiver, "myself");
        assert_eq!(written("ésuper.register()", Language::Swift).unwrap().receiver, "self");
        assert_eq!(written("this?.a.#b.register()", Language::Swift).unwrap().links, ["a", "#b"]);
        assert_eq!(written("super(arg).register()", Language::Swift).unwrap().receiver, "self");
    }

    #[test]
    fn zit_javascript_global_self_receiver() {
        assert_eq!(written("self.register()", Language::Javascript).unwrap().receiver, "globalThis.self");
    }

    #[test]
    fn zit_javascript_bound_self_receiver() {
        assert_eq!(written("self.register(); var self = this;", Language::Javascript).unwrap().receiver, "self");
    }
}
