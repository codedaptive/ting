// codechi:test rit
//! A CFML component and the components it extends (fork `name-matcher.ts:8779-8797`).

use super::cfml_chain::cfml_chain;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::HashSet;

/// A project of component files, each a class node named after its file.
fn project(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in files {
        let name = file.rsplit('/').next().and_then(|f| f.strip_suffix(".cfc")).unwrap_or(file);
        ctx.add_file(file, text);
        ctx.add_node(node(file, NodeKind::Class, name, name, file, Language::Cfml, 1));
    }
    ctx
}

fn chain_of(ctx: &MemoryContext, file: &str) -> HashSet<String> {
    cfml_chain(file, ctx, &ExactNameMemo::default())
}

fn set(files: &[&str]) -> HashSet<String> {
    files.iter().map(|f| f.to_string()).collect()
}

#[test]
fn follows_extends_in_tags_and_script_case_aside() {
    let ctx = project(&[
        ("A.cfc", "component extends=\"B\" {\n function f() {}\n}\n"),
        ("B.cfc", "<cfcomponent extends='lib.C'>\n<cffunction name=\"g\"></cffunction>\n</cfcomponent>\n"),
        ("lib/C.cfc", "COMPONENT EXTENDS = lib.D {\n}\n"),
        ("lib/D.cfc", "component {}\n"),
        // `extends` written after the first function is not the component's.
        ("E.cfc", "component {\n FUNCTION f() { x = \"extends=A\"; }\n}\n"),
        ("F.cfc", "<cfcomponent>\n<CFFUNCTION name=\"g\">extends=\"A\"</CFFUNCTION>\n</cfcomponent>\n"),
    ]);
    assert_eq!(chain_of(&ctx, "A.cfc"), set(&["A.cfc", "B.cfc", "lib/C.cfc", "lib/D.cfc"]));
    assert_eq!(chain_of(&ctx, "E.cfc"), set(&["E.cfc"]));
    assert_eq!(chain_of(&ctx, "F.cfc"), set(&["F.cfc"]));
    // A file that cannot be read extends nothing.
    assert_eq!(chain_of(&ctx, "Gone.cfc"), set(&["Gone.cfc"]));
}

#[test]
fn stops_at_a_cycle_and_at_thirty_files() {
    let ctx = project(&[("P.cfc", "component extends=\"Q\" {}\n"), ("Q.cfc", "component extends=\"P\" {}\n")]);
    assert_eq!(chain_of(&ctx, "P.cfc"), set(&["P.cfc", "Q.cfc"]));

    let texts: Vec<(String, String)> =
        (0..40).map(|i| (format!("C{i}.cfc"), format!("component extends=\"C{}\" {{}}\n", i + 1))).collect();
    let files: Vec<(&str, &str)> = texts.iter().map(|(f, t)| (f.as_str(), t.as_str())).collect();
    let ctx = project(&files);
    let expected: Vec<String> = (0..30).map(|i| format!("C{i}.cfc")).collect();
    assert_eq!(chain_of(&ctx, "C0.cfc"), expected.into_iter().collect::<HashSet<_>>());
}
