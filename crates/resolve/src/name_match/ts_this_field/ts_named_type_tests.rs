// codechi:test rit
use super::ts_named::TsNamed;
use super::ts_named_type::ts_named_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn answer(ctx: &MemoryContext, written: &str, skip: Option<&str>) -> Option<String> {
    let from = node("from", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 1);
    let r = uref("caller", "this.x.y", EdgeKind::Calls.into(), "b.ts", Language::Typescript, 2);
    match ts_named_type(written, &from, skip, &r, ctx, &JsImportResolver::new()) {
        TsNamed::Found(n) => Some(n.id),
        TsNamed::Outside => Some("outside".into()),
        TsNamed::Missing => None,
    }
}

fn named(ctx: &MemoryContext, written: &str) -> Option<String> {
    answer(ctx, written, Some("from"))
}

fn runners() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("from", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 1));
    ctx.add_node(node("var", NodeKind::Variable, "Runner", "Runner", "a.ts", Language::Typescript, 3));
    ctx.add_node(node("iface", NodeKind::Interface, "Runner", "Runner", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("cls", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 9));
    ctx
}

// Fork name-matcher.ts:30584-30585: without an import, the first class or interface of the name in `from`'s file,
// `from` itself passed over.
#[test]
fn zut_unimported_name_skips_from_and_takes_an_interface() {
    assert_eq!(named(&runners(), "Runner").as_deref(), Some("iface"));
}
// Fork :30585,30710: with no id to skip (`tsKnownTypeCall`'s `id: ''`), `from` itself is a candidate.
#[test]
fn zut_no_skip_id_takes_from_itself() {
    assert_eq!(answer(&runners(), "Runner", None).as_deref(), Some("from"));
}
// Fork :30584-30586: without an import, a dotted name names nothing.
#[test]
fn zut_unimported_dotted_name_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("emitter", NodeKind::Class, "lsp.Emitter", "lsp.Emitter", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("unqualified", NodeKind::Class, "Emitter", "Emitter", "a.ts", Language::Typescript, 6));
    assert_eq!(named(&ctx, "lsp.Emitter"), None);
}

fn outside(ambient: bool) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"pkg":"1"}}"#);
    ctx.add_file("a.ts", "import * as lsp from 'pkg';\nclass Runner extends lsp.Emitter {\n}\nclass Emitter {\n}\n");
    ctx.add_node(node("local", NodeKind::Class, "Emitter", "Emitter", "a.ts", Language::Typescript, 4));
    if ambient {
        ctx.add_file("types/pkg.d.ts", "declare module 'pkg' {\n const Emitter: number;\n export class Emitter {}\n}\n");
        ctx.add_node(node("const", NodeKind::Constant, "Emitter", "Emitter", "types/pkg.d.ts", Language::Typescript, 2));
        ctx.add_node(node("ambient", NodeKind::Class, "Emitter", "Emitter", "types/pkg.d.ts", Language::Typescript, 3));
    }
    ctx
}

// Fork :30570-30572: a head imported from a package outside the project, whose module no project file declares, is
// outside, not the file's own class of the last segment's name.
#[test]
fn zut_package_import_without_declaration_is_outside() {
    assert_eq!(named(&outside(false), "lsp.Emitter").as_deref(), Some("outside"));
}
// Fork :30572 with tsTypeDeclaredIn :30512-30515: the class or interface named by the last segment in the file declaring
// the package's module, past a constant of that name.
#[test]
fn zut_package_import_takes_the_ambient_declaration() {
    assert_eq!(named(&outside(true), "lsp.Emitter").as_deref(), Some("ambient"));
}
