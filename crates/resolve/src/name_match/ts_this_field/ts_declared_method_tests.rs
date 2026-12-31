// codechi:test rit
use super::ts_declared_method::ts_declared_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const CALL: &str = "src/app/use.ts";

fn methods(declared: &[(&str, &str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for &(id, qn, file) in declared {
        ctx.add_node(node(id, NodeKind::Method, "go", qn, file, Language::Typescript, 2));
    }
    ctx
}

fn pick(ctx: &MemoryContext, imported: Option<&str>) -> Option<String> {
    let r = uref("caller", "this.service.go", EdgeKind::Calls.into(), CALL, Language::Typescript, 3);
    ts_declared_method("Service", "go", imported, &r, ctx).map(|n| n.id)
}

// Fork name-matcher.ts:31051: with one declaration, the caller's later lookup answers, not this one.
#[test]
fn zut_one_declaration_is_none() {
    assert_eq!(pick(&methods(&[("only", "Service::go", "src/else/service.ts")]), None), None);
}
// Fork :31043-31050: only methods qualified `Service::go` or `…::Service::go` count, so one of them alone is None.
#[test]
fn zut_other_owners_do_not_count() {
    let ctx = methods(&[("only", "Service::go", "src/a/service.ts"), ("other", "MyService::go", "src/app/x.ts"), ("nested", "Service::Inner::go", "src/app/y.ts")]);
    assert_eq!(pick(&ctx, None), None);
}
// Fork :31052-31053: the declaration in the imported file answers, even when another is nearer the call.
#[test]
fn zut_imported_file_wins() {
    let ctx = methods(&[("near", "Service::go", "src/app/service.ts"), ("imported", "ns::Service::go", "src/remote/service.ts")]);
    assert_eq!(pick(&ctx, Some("src/remote/service.ts")).as_deref(), Some("imported"));
}
// Fork :31054-31066: with no imported declaration, the one sharing the most leading directories with the call's file.
#[test]
fn zut_nearest_directory_wins() {
    let ctx = methods(&[("far", "Service::go", "src/else/service.ts"), ("near", "Service::go", "src/app/sub/service.ts"), ("root", "Service::go", "service.ts")]);
    assert_eq!(pick(&ctx, Some("src/none.ts")).as_deref(), Some("near"));
}
// Fork :31064-31065: equally near declarations break the tie by UTF-16 code-unit order, not index order.
#[test]
fn zut_tie_breaks_by_path_order() {
    let cases = [
        ("ascii", [("b", "Service::go", "src/b/service.ts"), ("a", "Service::go", "src/a/service.ts")], "a"),
        ("utf16", [("astral", "Service::go", "src/\u{10000}/service.ts"), ("bmp", "Service::go", "src/\u{E000}/service.ts")], "astral"),
    ];
    for (label, declarations, expected) in cases {
        let ctx = methods(&declarations);
        assert_eq!(pick(&ctx, None).as_deref(), Some(expected), "{label}");
    }
}
