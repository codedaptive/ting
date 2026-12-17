// codechi:test rit
//! Python property decorators.

use super::is_python_property;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:513-520.
#[test]
fn zut_property_decorators_are_recognized() {
    for decorator in ["@property", "@cached_property", "@functools.cached_property"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", &format!("{decorator}\ndef value(self):\n    pass\n"));
        let mut method = node("value", NodeKind::Method, "value", "C::value", "a.py", Language::Python, 2);
        method.end_line = 3;
        assert!(is_python_property(&method, &ctx), "{decorator}");
    }
}

// Fork name-matcher.ts:513-520 scans the contiguous decorator stack, not just the nearest one.
#[test]
fn zut_property_with_another_decorator_in_stack_is_recognized() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@property\n@other\ndef value(self):\n    pass\n");
    let mut method = node("value", NodeKind::Method, "value", "C::value", "a.py", Language::Python, 3);
    method.end_line = 4;
    assert!(is_python_property(&method, &ctx));
}

// Fork name-matcher.ts:513-520 stops at the first non-decorator line.
#[test]
fn zut_fo6c_pyguard_earlier_property_does_not_decorate_plain_method() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C:\n    @property\n    def value(self):\n        return 1\n    def plain(self):\n        pass\n");
    let mut plain = node("plain", NodeKind::Method, "plain", "C::plain", "a.py", Language::Python, 5);
    plain.end_line = 6;
    assert!(!is_python_property(&plain, &ctx));
}

// Fork name-matcher.ts:513-520 rejects other decorators and non-method nodes.
#[test]
fn zut_other_decorators_and_non_methods_are_not_properties() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "@other\n@classmethod\ndef value(self):\n    pass\n");
    let mut method = node("value", NodeKind::Method, "value", "C::value", "a.py", Language::Python, 3);
    method.end_line = 4;
    assert!(!is_python_property(&method, &ctx));
    ctx.add_file("a.py", "@property\n@other\ndef value():\n    pass\n");
    method.kind = NodeKind::Function;
    assert!(!is_python_property(&method, &ctx));
    method.kind = NodeKind::Method;
    method.language = Language::Rust;
    assert!(!is_python_property(&method, &ctx));
}
