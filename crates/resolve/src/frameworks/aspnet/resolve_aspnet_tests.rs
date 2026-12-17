// codechi:test rit
use super::resolve_aspnet::resolve_aspnet;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork csharp.ts:71-138,399-428: each convention prefers its folders at its confidence; a model name written with
// type arguments its class does not declare, or a name no convention reads, has no answer; a Razor component tag
// reaches the component's partial class (Blazored/Toast BlazoredToasts.razor:11).
#[test]
fn zut_resolve_aspnet_applies_the_conventions_in_order() {
    let cs = Language::Csharp;
    let rows: [(&str, &str, Language, &str, &[(&str, NodeKind, &str, Language)], Option<(&str, f64)>); 9] = [
        ("controller", "UserController", cs, "", &[("a", NodeKind::Class, "src/a/UserController.cs", cs), ("ctl", NodeKind::Class, "src/Controllers/UserController.cs", cs)], Some(("ctl", 0.85))),
        ("interface service", "IUserService", cs, "", &[("a", NodeKind::Interface, "src/a/IUserService.cs", cs), ("svc", NodeKind::Interface, "src/Services/IUserService.cs", cs)], Some(("svc", 0.85))),
        ("repository", "OrderRepository", cs, "", &[("a", NodeKind::Class, "src/a/OrderRepository.cs", cs), ("repo", NodeKind::Class, "src/Data/OrderRepository.cs", cs)], Some(("repo", 0.85))),
        ("model", "Customer", cs, "", &[("a", NodeKind::Class, "src/a/Customer.cs", cs), ("model", NodeKind::Class, "src/Domain/Customer.cs", cs)], Some(("model", 0.7))),
        ("dto", "Order2Dto", cs, "", &[("a", NodeKind::Class, "src/a/Order2Dto.cs", cs), ("dto", NodeKind::Class, "src/DTOs/Order2Dto.cs", cs)], Some(("dto", 0.8))),
        ("model kind", "Customer", cs, "", &[("record", NodeKind::Struct, "src/Models/Customer.cs", cs)], None),
        ("arity", "Grid", cs, "Grid<int> g;", &[("grid", NodeKind::Class, "src/Models/Grid.cs", cs)], None),
        ("no convention", "customer2", cs, "", &[("lower", NodeKind::Class, "src/Models/customer2.cs", cs)], None),
        ("razor component", "BlazoredToast", Language::Razor, "", &[("component", NodeKind::Component, "src/BlazoredToast.razor", Language::Razor), ("partial", NodeKind::Class, "src/BlazoredToast.razor.cs", cs)], Some(("partial", 0.7))),
    ];
    for (label, name, language, line, decls, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/Web/Caller.cs", line);
        ctx.add_file("src/Models/Grid.cs", "class Grid {}\n");
        for (id, kind, file, lang) in decls {
            ctx.add_node(node(id, *kind, name, name, file, *lang, 1));
        }
        let mut r = uref("caller", name, EdgeKind::References.into(), "src/Web/Caller.cs", language, 1);
        r.column = 0;
        let got = resolve_aspnet(&r, &ctx).map(|a| (a.target_node_id, a.confidence));
        assert_eq!(got.as_ref().map(|(id, c)| (id.as_str(), *c)), expected, "{label}");
    }
}
