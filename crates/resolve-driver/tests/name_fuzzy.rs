//! `match_reference` enables the fuzzy last resort (fork `matchReferenceInner` step 4, name-matcher.ts:32939-32941)
//! for Swift, Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and COBOL; Rust scope and call-shape guards
//! reject ineligible namesakes.

use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_go_memo::GoMemo;
use resolve_driver::match_reference;
use resolve_name_memo::ExactNameMemo;
use resolve_scope_data::RustMemo;
use resolve_type_memo::SwiftMemo;

fn start(file: &str, language: Language) -> Node {
    node(
        "m",
        NodeKind::Method,
        "start",
        "Loader::start",
        file,
        language,
        1,
    )
}

fn import(file: &str, language: Language) -> UnresolvedRef {
    uref("file", "start", EdgeKind::Imports.into(), file, language, 1)
}

fn answer(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, ResolvedBy, f64)> {
    match_reference(
        r,
        &context_of(nodes),
        &SwiftMemo::default(),
        &RustMemo::default(),
        &ExactNameMemo::default(),
        &GoMemo::default(),
        &JsImportResolver::new(),
    )
    .map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

#[test]
fn the_admitted_languages_fall_to_the_fuzzy_match_when_exact_name_has_nothing() {
    let rows = [
        (Language::Swift, "App/Main.swift", "App/Loader.swift"),
        (Language::Objc, "SD/Main.m", "SD/Loader.m"),
        (Language::Cfml, "app/index.cfm", "app/Loader.cfc"),
        (Language::Cfscript, "app/Main.cfc", "app/Loader.cfc"),
        (Language::Cfquery, "app/report.cfm", "app/Loader.cfc"),
        (Language::Lua, "src/main.lua", "src/loader.lua"),
        (Language::Luau, "src/main.luau", "src/loader.luau"),
        (Language::Cobol, "src/MAIN.cbl", "src/LOADER.cbl"),
    ];
    for (language, from, to) in rows {
        let got = answer(&import(from, language), vec![start(to, language)]);
        assert_eq!(got, Some(("m".into(), ResolvedBy::Fuzzy, 0.5)), "{language:?}");
    }
}

#[test]
fn a_language_without_its_fork_fuzzy_filters_ported_takes_no_fuzzy_match() {
    let rows = [
        (Language::Typescript, "src/main.ts", "src/loader.ts"),
        (Language::Php, "src/main.php", "src/Loader.php"),
        (Language::Go, "pkg/main.go", "pkg/loader.go"),
    ];
    for (language, from, to) in rows {
        assert_eq!(answer(&import(from, language), vec![start(to, language)]), None, "{language:?}");
    }
}
