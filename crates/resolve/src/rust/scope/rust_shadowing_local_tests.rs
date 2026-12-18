// codechi:test rit
use super::rust_shadowing_local::rust_shadowing_local;
use crate::rust::modules::rust_ref_offset;
use crate::rust::scopes::RustBindingKind;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_shadowing_word_neighbours_and_line_limits() {
        use ::resolve_base::context::MemoryContext;
        use ::resolve_base::test_support::{node, uref};
        use ::shared::{Language, NodeKind};

        for (written, expected) in [
            ("foo", true),
            ("(foo)", true),
            ("éfoo", false),
            ("fooé", false),
            ("$foo", false),
            ("foo$", false),
            ("_foo", false),
            ("foo_", false),
            ("x\nfoo", true),
        ] {
            let src = format!("fn f(foo: fn()) {{\n{written}\n    foo();\n}}\n");
            let mut ctx = MemoryContext::default();
            ctx.add_file("src/lib.rs", &src);
            ctx.add_node(node("f", NodeKind::Function, "f", "f", "src/lib.rs", Language::Rust, 2));
            let mut r = uref("f", "foo", CALLS, "src/lib.rs", Language::Rust, if written.contains('\n') { 4 } else { 3 });
            r.column = 4;
            let memo = RustMemo::default();
            let cx = RustCx { ctx: &ctx, memo: &memo };
            assert_eq!(rust_shadowing_local("foo", &r, rust_ref_offset(&r, cx), None, cx).is_some(), expected, "{written:?}");
        }
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_parameter_shadows_but_a_name_no_local_binds_does_not() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let shadow = p.at("shadow", CALLS, 12, 4);
    let local = rust_shadowing_local("shadow", &shadow, rust_ref_offset(&shadow, cx), None, cx);
    assert_eq!(local.map(|b| b.kind), Some(RustBindingKind::Param));
    let take = p.at("take", CALLS, 7, 4);
    assert_eq!(rust_shadowing_local("take", &take, rust_ref_offset(&take, cx), None, cx), None);
}

/// The name is written as a word when a neighbour is absent or neither a Unicode word character (the regex crate's
/// `\w`: letters, marks, digits, connector punctuation, joiners) nor `$`.
#[test]
fn zit_rust_shadowing_local_reads_the_written_word_by_unicode_word_class() {
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::{node, uref};
    use ::shared::{Language, NodeKind};

    for (name, written, expected) in [
        ("foo", "foo1", false),
        ("foo", "1foo", false),
        ("foo", "\u{0663}foo", false),
        ("foo", "foo\u{301}", false),
        ("foo", "\u{301}foo", false),
        ("foo", "foo\u{200D}", false),
        ("foo", "\u{200D}foo", false),
        ("foo", "\u{203F}foo", false),
        ("foo", "\u{20AC}foo\u{2014}", true),
        ("foo", "foo = 1;", true),
        ("foo", "let x = foo", true),
        ("foo", "$foo foo$ foo", true),
        ("aa", "aaa", false),
        ("aa", "aaa aa", true),
    ] {
        let src = format!("fn f({name}: fn()) {{\n{written}\n    {name}();\n}}\n");
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/lib.rs", &src);
        ctx.add_node(node("f", NodeKind::Function, "f", "f", "src/lib.rs", Language::Rust, 2));
        let mut r = uref("f", name, CALLS, "src/lib.rs", Language::Rust, 3);
        r.column = 4;
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        assert_eq!(rust_shadowing_local(name, &r, rust_ref_offset(&r, cx), None, cx).is_some(), expected, "{name} {written:?}");
    }
}
