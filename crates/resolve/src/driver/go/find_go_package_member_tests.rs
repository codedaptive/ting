// codechi:test rit
use super::{find_go_package_member, GoImport, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{Language, NodeKind, ReferenceKind};

fn exported(id: &str, kind: NodeKind, name: &str, file: &str, flag: Option<bool>) -> ::shared::Node {
    let mut n = node(id, kind, name, name, file, Language::Go, 1);
    n.is_exported = flag;
    n
}

/// Fork 4fdda779, src/resolution/import-resolver.ts:4211-4241.
#[test]
fn finds_the_exported_non_method_member_in_the_import_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    for n in [
        exported("open", NodeKind::Function, "Open", "store/open.go", Some(true)),
        exported("run_method", NodeKind::Method, "Run", "store/worker.go", Some(true)),
        exported("run_fn", NodeKind::Function, "Run", "store/run.go", Some(true)),
        exported("stop_method", NodeKind::Method, "Stop", "store/worker.go", Some(true)),
        exported("manager", NodeKind::Struct, "Manager", "store/manager.go", Some(true)),
        exported("hidden_none", NodeKind::Function, "Hidden", "store/hidden.go", None),
        exported("secret_false", NodeKind::Function, "Secret", "store/secret.go", Some(false)),
        exported("deep", NodeKind::Function, "Deep", "store/sub/deep.go", Some(true)),
        exported("elsewhere", NodeKind::Function, "Elsewhere", "other/elsewhere.go", Some(true)),
        exported("handler", NodeKind::Function, "Handler", "http/handler.go", Some(true)),
    ] {
        ctx.add_node(n);
    }
    let store = GoImport { local_name: "store".into(), source: "example.com/project/store".into() };
    let http = GoImport { local_name: "http".into(), source: "net/http".into() };
    let r = uref("caller", "store.X", ReferenceKind::FunctionRef, "main.go", Language::Go, 3);
    let memo = GoMemo::default();
    let rows: [(&str, &str, &GoImport, Option<&str>); 9] = [
        ("exported function in the import's directory", "Open", &store, Some("open")),
        ("a method is skipped for the next function", "Run", &store, Some("run_fn")),
        ("a method alone is no member", "Stop", &store, None),
        ("a struct is a member", "Manager", &store, Some("manager")),
        ("is_exported unknown", "Hidden", &store, None),
        ("is_exported false", "Secret", &store, None),
        ("namesake only in a subdirectory", "Deep", &store, None),
        ("namesake only in another package", "Elsewhere", &store, None),
        ("import no project module maps", "Handler", &http, None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, member, import, want)| {
            let got = find_go_package_member(member, import, &r, &ctx, &memo).map(|n| n.id);
            (got.as_deref() != *want).then(|| format!("{label}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
