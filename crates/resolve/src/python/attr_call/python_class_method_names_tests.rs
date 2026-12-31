// codechi:test zut
use super::python_class_method_names;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language::Python, NodeKind::{Class, Function, Method}};

#[test]
fn own_and_inherited_names_follow_depth_first_budget() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", concat!(
        "class A(B, F): pass\nclass B(C): pass\nclass C(D): pass\n",
        "class D(E): pass\nclass E(B): pass\nclass F: pass\n",
    ));
    let classes = [("A", 1), ("B", 2), ("C", 3), ("D", 4), ("E", 5), ("F", 6)]
        .map(|(name, line)| node(name, Class, name, name, "a.py", Python, line));
    for class in &classes {
        ctx.add_node(class.clone());
    }
    for (name, qualified, line) in [("own", "A::own", 1), ("base", "Outer::E::base", 5), ("last", "F::last", 6)] {
        ctx.add_node(node(name, Method, name, qualified, "a.py", Python, line));
    }
    ctx.add_node(node("x", Method, "skip", "AA::skip", "a.py", Python, 1));
    ctx.add_node(node("y", Function, "other", "A::other", "a.py", Python, 1));
    for (class, expected) in [
        (&classes[0], &["base", "own"][..]),
        (&classes[1], &["base"][..]),
        (&classes[5], &["last"][..]),
    ] {
        let got = python_class_method_names(class, &ctx);
        assert_eq!(got.iter().map(String::as_str).collect::<Vec<_>>(), expected, "{}", class.name);
    }
}
