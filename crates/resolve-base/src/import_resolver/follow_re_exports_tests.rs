// codechi:test rit
//! `follow_re_exports`: what a barrel forwards.

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use super::test_fixture::{decl, project};
use ::shared::Language;
use ::shared::NodeKind;

fn follow(
    files: &[(&str, &str)],
    nodes: Vec<::shared::Node>,
    want: ExportWant,
) -> Option<String> {
    let ctx = project(files, nodes);
    JsImportResolver::new()
        .follow_re_exports(
            &ctx,
            files[0].0,
            &want,
            Language::Typescript,
            &mut HashSet::new(),
            1,
        )
        .map(|n| format!("{}@{}", n.name, n.file_path))
}

fn named(name: &str) -> ExportWant {
    ExportWant {
        is_default: false,
        is_namespace: false,
        exported_name: name.into(),
        member_name: None,
    }
}

#[test]
fn a_renamed_re_export_looks_for_the_original_name_upstream() {
    let nodes = vec![decl(NodeKind::Function, "signIn", "auth.ts", 1, true)];
    let files = [
        ("index.ts", "export { signIn as login } from './auth';\n"),
        ("auth.ts", ""),
    ];
    assert_eq!(
        follow(&files, nodes.clone(), named("login")).as_deref(),
        Some("signIn@auth.ts")
    );
    assert_eq!(follow(&files, nodes, named("signIn")), None);
}

#[test]
fn a_default_re_export_asks_upstream_for_its_default() {
    let nodes = vec![decl(NodeKind::Component, "RealButton", "b.svelte", 1, true)];
    let files = [
        ("index.ts", "export { default as Foo } from './b.svelte';\n"),
        ("b.svelte", ""),
    ];
    assert_eq!(
        follow(&files, nodes, named("Foo")).as_deref(),
        Some("RealButton@b.svelte")
    );
}

#[test]
fn a_module_that_cannot_be_resolved_is_skipped_for_the_next_forward() {
    let nodes = vec![decl(NodeKind::Function, "f", "b.ts", 1, true)];
    let files = [
        (
            "index.ts",
            "export { f } from 'lodash';\nexport { f } from './b';\n",
        ),
        ("b.ts", ""),
    ];
    assert_eq!(follow(&files, nodes, named("f")).as_deref(), Some("f@b.ts"));
}

#[test]
fn a_namespace_member_continues_in_the_module_and_a_wildcard_forwards_the_rest() {
    let nodes = vec![decl(NodeKind::Function, "fn", "core.ts", 1, true)];
    let files = [
        ("index.ts", "export * as core from './core';\n"),
        ("core.ts", ""),
    ];
    let want = ExportWant {
        is_default: false,
        is_namespace: true,
        exported_name: "core".into(),
        member_name: Some("core.fn".into()),
    };
    assert_eq!(
        follow(&files, nodes.clone(), want).as_deref(),
        Some("fn@core.ts")
    );
    let files = [("index.ts", "export * from './core';\n"), ("core.ts", "")];
    assert_eq!(
        follow(&files, nodes, named("fn")).as_deref(),
        Some("fn@core.ts")
    );
}

#[test]
fn a_file_with_no_re_exports_forwards_nothing() {
    assert_eq!(
        follow(&[("index.ts", "export const a = 1;\n")], vec![], named("a")),
        None
    );
}
