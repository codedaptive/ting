use resolve_base_model::context::MemoryContext;
use resolve_language_fake::{call, graph_node};
use resolve_method_owners::{declared_supertypes, is_undeclared_type_name};
use shared_model::{Language, NodeKind};

#[test]
fn only_types_in_the_same_family_declare_a_name() {
    let mut ctx = MemoryContext::default();
    let r = call("Box.open", Language::Java);
    assert!(!is_undeclared_type_name("box", &r, &ctx));
    assert!(is_undeclared_type_name("Box", &r, &ctx));
    let mut n = graph_node("box", "file", Language::Kotlin);
    n.name = "Box".into();
    n.kind = NodeKind::Class;
    assert!(declared_supertypes(&n, &ctx).is_empty());
    ctx.add_file("file", "class Box : Base(), Runnable {}");
    assert_eq!(declared_supertypes(&n, &ctx), ["Base", "Runnable"]);
    ctx.add_node(n);
    assert!(!is_undeclared_type_name("Box", &r, &ctx));
    let other = call("Box.open", Language::Ruby);
    assert!(is_undeclared_type_name("Box", &other, &ctx));
}
