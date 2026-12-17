// codechi:test rit
use super::resolve_vapor_handler::resolve_vapor_handler;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::NodeKind;

#[test]
fn zut_regex_once_u1_dotted_extensions_escape_and_do_not_crosstalk() {
    let mut ctx = MemoryContext::default();
    for (file, text, id) in [
        ("A.swift", "extension A+B .\n Widget {\n func show() {}\n}", "plus"),
        ("B.swift", "extension AAB.Widget {\n func show() {}\n}", "plain"),
        ("C.swift", "extension A+B.WidgetExtra {\n func show() {}\n}", "decoy"),
    ] {
        ctx.add_file(file, text);
        let mut owner = target("Widget", NodeKind::Class, file);
        owner.id = format!("{id}-owner");
        owner.end_line = 4;
        ctx.add_node(owner);
        let mut method = target("show", NodeKind::Method, file);
        method.id = id.into();
        method.qualified_name = "Widget::show".into();
        method.start_line = 3;
        method.end_line = 3;
        ctx.add_node(method);
    }
    let r = reference("A+B.Widget@show");
    assert_eq!(resolve_vapor_handler(Some("A+B.Widget"), "show", &r, &ctx), Some("plus".into()));
    assert_eq!(resolve_vapor_handler(Some("AAB.Widget"), "show", &r, &ctx), Some("plain".into()));
}

#[test]
fn zut_named_owners_never_fall_back_to_unrelated_methods() {
    let mut ctx = MemoryContext::default();
    let mut first = target("show", NodeKind::Method, "App/One.swift");
    first.qualified_name = "One::show".into();
    ctx.add_node(first.clone());
    let mut second = target("show", NodeKind::Method, "App/Two.swift");
    second.qualified_name = "Two::show".into();
    ctx.add_node(second);
    let r = reference("One@show");
    assert_eq!(
        resolve_vapor_handler(Some("One"), "show", &r, &ctx),
        Some(first.id)
    );
    assert_eq!(
        resolve_vapor_handler(Some("Missing"), "show", &r, &ctx),
        None
    );
    assert_eq!(resolve_vapor_handler(None, "show", &r, &ctx), None);
}

#[test]
fn zut_bare_top_level_handler_is_unique_across_files_or_prefers_its_own_file() {
    let mut ctx = MemoryContext::default();
    let first = target("hello", NodeKind::Function, "App/One.swift");
    ctx.add_node(first.clone());
    let mut r = reference("@hello");
    assert_eq!(
        resolve_vapor_handler(None, "hello", &r, &ctx),
        Some(first.id)
    );
    let own = target("hello", NodeKind::Function, "App/Caller.swift");
    ctx.add_node(own.clone());
    assert_eq!(resolve_vapor_handler(None, "hello", &r, &ctx), Some(own.id));
    r.file_path = "Elsewhere.swift".into();
    assert_eq!(resolve_vapor_handler(None, "hello", &r, &ctx), None);
}
