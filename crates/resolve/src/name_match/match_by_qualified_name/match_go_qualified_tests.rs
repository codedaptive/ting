// codechi:test rit
//! `match_go_qualified`: a project import binds the package's own exported member, and no other reference.

use super::match_go_qualified::match_go_qualified;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn exported(id: &str, name: &str, file: &str) -> Node {
    let mut n = node(id, NodeKind::Function, name, name, file, Language::Go, 1);
    n.is_exported = Some(true);
    n
}

/// Fork 4fdda779, src/resolution/import-resolver.ts:4182-4241.
#[test]
fn binds_the_member_of_the_imported_project_package() {
    let mut ctx = context_of(vec![exported("open", "Open", "store/open.go"), exported("deep", "Deep", "store/sub/deep.go")]);
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("main.go", "package main\nimport \"example.com/project/store\"\nfunc main() { store.Open() }\n");
    ctx.add_file("main.ts", "import * as store from './store'\n");
    let rows: [(&str, &str, &str, Language, Option<(&str, f64, ResolvedBy)>); 4] = [
        ("call through a project import", "store.Open", "main.go", Language::Go, Some(("open", 0.9, ResolvedBy::Import))),
        ("member only in a subdirectory", "store.Deep", "main.go", Language::Go, None),
        ("not a Go reference", "store.Open", "main.ts", Language::Typescript, None),
        ("qualifier that is no import", "other.Open", "main.go", Language::Go, None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, name, file, language, want)| {
            let r = uref("caller", name, EdgeKind::Calls.into(), file, *language, 3);
            let got = match_go_qualified(&r, &ctx, &GoMemo::default()).map(|m| (m.target_node_id, m.confidence, m.resolved_by));
            let got = got.as_ref().map(|(id, c, by)| (id.as_str(), *c, *by));
            (got != *want).then(|| format!("{label}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
