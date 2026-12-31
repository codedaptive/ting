// codechi:test rit
use super::fits_bare_python_call;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn never() -> bool {
    unreachable!("the decision does not need this fact")
}

/// Fork name-matcher.ts:4663-4664: methods are rejected even in the caller's file.
#[test]
fn zut_python_fit_rejects_same_file_method() {
    let n = node("red", NodeKind::Method, "red", "red", "a.py", Language::Python, 1);
    assert!(!fits_bare_python_call(&n, "a.py", never, never, never));
}

/// Fork name-matcher.ts:4664: a non-method of the caller's file is kept whatever the other facts say.
#[test]
fn zut_python_fit_keeps_same_file_node() {
    for kind in [NodeKind::Function, NodeKind::Variable, NodeKind::Class] {
        let n = node("red", kind, "red", "red", "a.py", Language::Python, 1);
        assert!(fits_bare_python_call(&n, "a.py", never, never, never), "{kind:?}");
    }
}

/// Fork name-matcher.ts:4666: an outside import rejects another file's node, fixture or not.
#[test]
fn zut_python_fit_rejects_outside_import() {
    let n = node("red", NodeKind::Function, "red", "red", "b.py", Language::Python, 1);
    assert!(!fits_bare_python_call(&n, "a.py", || true, never, never));
}

/// Fork name-matcher.ts:4669: another file's node is kept when it is a fixture in reach or the name is unbound.
#[test]
fn zut_python_fit_fixture_or_unbound() {
    let n = node("red", NodeKind::Function, "red", "red", "b.py", Language::Python, 1);
    assert!(fits_bare_python_call(&n, "a.py", || false, || true, never));
    assert!(!fits_bare_python_call(&n, "a.py", || false, || false, || true));
    assert!(fits_bare_python_call(&n, "a.py", || false, || false, || false));
}

mod integration {
    use super::*;
    use super::super::python_exact_name_filter;
    use crate::name_match::ExactNameMemo;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::uref;
    use ::shared::{EdgeKind, Node};

    /// Fork name-matcher.ts:4663-4666: method rejection precedes same-file acceptance; outside imports reject other files.
    #[test]
    fn zit_python_fit_method_same_file_and_outside_import_order() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "from remote import red\nred()\n");
        let mut r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 2);
        r.column = 0;
        let memo = ExactNameMemo::default();
        let fits = |n: &Node| python_exact_name_filter(&r, &ctx, &memo).is_none_or(|admits| admits(n));
        let mut n = node("red", NodeKind::Method, "red", "red", "a.py", Language::Python, 1);
        assert!(!fits(&n));
        n.kind = NodeKind::Function;
        assert!(fits(&n));
        n.file_path = "b.py".into();
        assert!(!fits(&n));
    }

    /// Fork name-matcher.ts:4669: an in-reach fixture survives a parameter binding, an ordinary function does not.
    #[test]
    fn zit_python_fit_fixture_survives_parameter() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/test_a.py", "def test_red(red):\n    red()\n");
        let mut f = node("test", NodeKind::Function, "test_red", "test_red", "tests/test_a.py", Language::Python, 1);
        f.end_line = 2;
        ctx.add_node(f);
        let mut r = uref("test", "red", EdgeKind::Calls.into(), "tests/test_a.py", Language::Python, 2);
        r.column = 4;
        let memo = ExactNameMemo::default();
        let fits = |n: &Node| python_exact_name_filter(&r, &ctx, &memo).is_none_or(|admits| admits(n));
        let mut n = node("red", NodeKind::Function, "red", "red", "tests/conftest.py", Language::Python, 1);
        assert!(fits(&n));
        n.file_path = "other.py".into();
        assert!(!fits(&n));
    }
}
