// codechi:test zut
use super::{python_annotated_return, PythonTypeAnswer};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language::Python, NodeKind::Class};

#[test]
fn resolves_annotation_in_factory_file() {
    use PythonTypeAnswer::{Class as Project, Runtime, Unknown};
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C: pass\nclass D: pass\n");
    let c = node("c", Class, "C", "C", "a.py", Python, 1);
    let d = node("d", Class, "D", "D", "a.py", Python, 2);
    ctx.add_node(c.clone());
    ctx.add_node(d.clone());
    for (annotation, receiver, expected) in [
        ("Optional[D]", Some(c.clone()), Project(d)),
        ("typing.Self", Some(c.clone()), Project(c)),
        ("Self", None, Unknown),
        ("list[D]", None, Runtime),
        ("Missing", None, Unknown),
    ] {
        assert_eq!(python_annotated_return(annotation, receiver, "a.py", &ctx), expected, "{annotation}");
    }
}
