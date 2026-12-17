//! `follow_re_exports`: what a barrel forwards.

use std::collections::HashSet;

use resolve_base_exports::ExportWant;
use resolve_base_resolver::JsImportResolver;
use crate::fixtures::{decl, project};
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn follow(
    files: &[(&str, &str)],
    nodes: Vec<::shared_model::Node>,
    want: ExportWant,
) -> Option<String> {
    let ctx = project(files, nodes);
    JsImportResolver::new()
        .find_exported_symbol(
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
fn a_named_reexport_uses_the_upstream_name_and_skips_missing_modules() {
    let nodes = vec![
        decl(NodeKind::Function, "signIn", "auth.ts", 1, true),
        decl(NodeKind::Component, "RealButton", "b.svelte", 1, true),
    ];
    let files = [
        ("index.ts", "export { login } from 'missing';\nexport { signIn as login } from './auth';\nexport { default as Foo } from './b.svelte';\n"),
        ("auth.ts", ""),
        ("b.svelte", ""),
    ];
    for (name, expected) in [
        ("login", Some("signIn@auth.ts")),
        ("signIn", None),
        ("Foo", Some("RealButton@b.svelte")),
    ] {
        assert_eq!(follow(&files, nodes.clone(), named(name)).as_deref(), expected, "{name}");
    }
}
