// codechi:test rit
use super::rust_call_value_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_pointer_constructor_keeps_its_held_type_and_does_not_accept_a_try() {
    let src = "pub struct Item;\nfn f() { here(); }";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let s = rust_scopes_of("src/lib.rs", cx).unwrap();
    let at = src.find("here()").unwrap();
    let r = source_ref(
        src,
        "here()",
        "new",
        "f",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let made = rust_call_value_type(("Box::new", "Item"), (0, 0), at, &s, &r, cx, 0).unwrap();
    assert_eq!(made.text, "Item");
    assert_eq!(made.wrappers, ["Box"]);
    assert!(rust_call_value_type(("Box::new", "Item"), (1, 0), at, &s, &r, cx, 0).is_none());
}

// Fork 4fdda779 name-matcher.ts:12502-12508, 12516-12521.
const CALL_SRC: &str = "pub struct Item;\npub struct Holder { inner: Item }\nimpl Holder { fn f(&self, x: Item, a: Holder) { here(); } }\nfn foo() -> Item { Item }\n";

fn call_text(callee: &str, args: &str, unwraps: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", CALL_SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let scopes = rust_scopes_of("src/lib.rs", cx).unwrap();
    let at = CALL_SRC.find("here()").unwrap();
    let r = source_ref(CALL_SRC, "here()", "here", "f", "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
    rust_call_value_type((callee, args), (unwraps, 0), at, &scopes, &r, cx, 0).map(|t| t.text)
}

fn unit_call_text(callee: &str) -> Option<String> {
    let ctx = ::resolve_base::context::MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let scopes = crate::rust::scopes::read_rust_scopes("here");
    let r = source_ref("here", "here", "here", "f", "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
    rust_call_value_type((callee, "x"), (0, 0), 0, &scopes, &r, cx, 0).map(|w| w.text)
}

#[test]
fn zut_clone_parenthesized_local_is_not_typed_as_receiver() {
    let src = "fn f(x: Item) { here(); }";
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_disk_file("src/lib.rs", src);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let scopes = rust_scopes_of("src/lib.rs", cx).unwrap();
    let at = src.find("here").unwrap();
    let r = source_ref(src, "here", "clone", "f", "src/lib.rs", ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!(super::rust_value_type::rust_value_type("(x)", at, &scopes, &r, cx, 0).map(|w| w.text).as_deref(), Some("Item"));
    assert_eq!(rust_call_value_type(("(x).clone", ""), (0, 0), at, &scopes, &r, cx, 0).map(|w| w.text), None);
}

#[test]
fn zut_callee_some_is_option() {
    assert_eq!(unit_call_text("Some").as_deref(), Some("Option<_>"));
}

#[test]
fn zut_callee_ok_is_result() {
    assert_eq!(unit_call_text("Ok").as_deref(), Some("Result<_, _>"));
}

#[test]
fn zut_callee_err_is_result() {
    assert_eq!(unit_call_text("Err").as_deref(), Some("Result<_, _>"));
}

#[test]
fn zut_callee_screaming_case_has_no_type() {
    assert_eq!(unit_call_text("FOO"), None);
}

#[test]
fn zut_regex_pin_trailing_turbofish_is_stripped() {
    assert_eq!(unit_call_text("Some::<T>").as_deref(), Some("Option<_>"));
}

#[test]
fn zut_regex_pin_whitespace_inside_turbofish_is_stripped() {
    assert_eq!(unit_call_text("Some::< T >").as_deref(), Some("Option<_>"));
}

#[test]
fn zut_regex_pin_parenthesized_turbofish_is_not_stripped() {
    assert_eq!(unit_call_text("Some::<(T)>"), None);
}

#[test]
fn zut_regex_pin_turbofish_before_constructor_is_not_stripped() {
    assert_eq!(unit_call_text("Some::<T>::Variant").as_deref(), Some("Some::<T>::Variant"));
}

#[test]
fn zut_regex_pin_turbofish_before_new_is_not_stripped() {
    assert_eq!(unit_call_text("Vec::<u8>::new"), None);
}

#[test]
fn zut_regex_pin_turbofish_before_trailing_newline_is_not_stripped() {
    assert_eq!(unit_call_text("Some::<T>\n"), None);
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_clone_bare_local_keeps_its_declared_type() {
        assert_eq!(call_text("x.clone", "", 0).as_deref(), Some("Item"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_clone_self_field_is_not_typed_as_the_field() {
        assert_eq!(call_text("self.inner.clone", "", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_clone_local_field_is_not_typed_as_the_field() {
        assert_eq!(call_text("a.inner.clone", "", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_clone_parenthesized_local_is_not_a_bare_local() {
        assert_eq!(call_text("(x).clone", "", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_clone_call_receiver_is_not_a_bare_local() {
        assert_eq!(call_text("foo().clone", "", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_some_is_option() {
        assert_eq!(call_text("Some", "x", 0).as_deref(), Some("Option<_>"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_some_unwraps_to_the_placeholder() {
        assert_eq!(call_text("Some", "x", 1).as_deref(), Some("_"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_ok_is_result() {
        assert_eq!(call_text("Ok", "x", 0).as_deref(), Some("Result<_, _>"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_err_is_result() {
        assert_eq!(call_text("Err", "x", 0).as_deref(), Some("Result<_, _>"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_screaming_case_has_no_type() {
        assert_eq!(call_text("FOO", "x", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_qualified_screaming_case_has_no_type() {
        assert_eq!(call_text("m::MAKE", "x", 0), None);
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_tuple_struct_keeps_its_type() {
        assert_eq!(call_text("Wrapper", "x", 0).as_deref(), Some("Wrapper"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_callee_variant_has_its_enum_type() {
        assert_eq!(call_text("Message::Text", "x", 0).as_deref(), Some("Message"));
    }
}
