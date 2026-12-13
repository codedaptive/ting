use resolve_base_python_scope::{python_global_bindings, PythonBinding};
use resolve_base_model::context::MemoryContext;
use resolve_base_model::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:1092-1108: module and declared-global writes count, locals and main guard do not.
#[test]
fn zut_global_bindings_include_declared_global_only() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = A()\ndef f():\n    global x\n    x = B()\ndef g():\n    x = C()\nif __name__ == '__main__':\n    x = D()");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 4;
    let mut g = node("g", NodeKind::Function, "g", "g", "a.py", Language::Python, 5);
    g.end_line = 6;
    ctx.add_node(f);
    ctx.add_node(g);
    let bindings = python_global_bindings("x", "a.py", &ctx);
    assert_eq!(bindings.len(), 2);
    assert!(matches!(&bindings[0], PythonBinding::Assign { value, .. } if value == "A()"));
    assert!(matches!(&bindings[1], PythonBinding::Assign { value, .. } if value == "B()"));
}

// Fork name-matcher.ts:1103-1104: a `global` declared in a class body adds no region; the class's lines are not
// module lines.
#[test]
fn zut_global_bindings_class_body_global_adds_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = A()\nclass K:\n    global x\n    x = B()");
    let mut k = node("k", NodeKind::Class, "K", "K", "a.py", Language::Python, 2);
    k.end_line = 4;
    ctx.add_node(k);
    let bindings = python_global_bindings("x", "a.py", &ctx);
    assert_eq!(bindings.len(), 1);
    assert!(matches!(&bindings[0], PythonBinding::Assign { value, .. } if value == "A()"));
}
