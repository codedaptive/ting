// codechi:test rit
//! `match_reference` enables the fuzzy last resort (fork `matchReferenceInner` step 4, name-matcher.ts:32939-32941)
//! for Swift, Objective-C, Rust, CFML, CFScript, CFQuery, Lua, Luau and COBOL; Rust scope and call-shape guards
//! reject ineligible namesakes.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::declared;
use ::resolve_base::test_support::node;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A method `Loader::start`, which an `imports` reference never reaches by exact name (no language imports a member).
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

/// Each row: a language, the importing file and the file of its own-language `start` method; an admitted language
/// falls to the fuzzy match when exact name has nothing.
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

/// A language whose fork fuzzy filters are not all ported takes no fuzzy match.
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

/// The file and start line of what `match_reference` answers for the Rust call `name`, written at `text` in
/// `caller_file` (whose `caller` makes it).
fn rust_call(
    files: &[(&str, &str)],
    caller_file: &str,
    text: &str,
    name: &str,
) -> Option<(String, u32)> {
    use ::resolve_base::context::ResolutionContext;
    let ctx = rust_project(files);
    let source = files
        .iter()
        .find(|(p, _)| *p == caller_file)
        .map_or("", |(_, s)| *s);
    let from = declared(&ctx, caller_file, "caller");
    let r = source_ref(
        source,
        text,
        name,
        &from.id,
        caller_file,
        EdgeKind::Calls.into(),
    );
    match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .and_then(|m| ctx.get_node_by_id(&m.target_node_id))
        .map(|n| (n.file_path, n.start_line))
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_bare_call_names_no_free_function_it_does_not_bring_into_scope() {
    // fork name-matcher.ts:29181 (isRustNameInScope): `helper()` with no `use` names no function of another module.
    let files = [
        ("src/util.rs", "pub fn helper() {}\n"),
        ("src/caller.rs", "pub fn caller() {\n    helper();\n}\n"),
    ];
    assert_eq!(
        rust_call(&files, "src/caller.rs", "helper()", "helper"),
        None
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_bare_call_names_no_method_of_its_name() {
    // fork name-matcher.ts:5964-5967,29206 (isRustGoCallTarget): a bare call cannot name a method in another file.
    let files = [
        (
            "src/buf.rs",
            "pub struct Buf;\nimpl Buf {\n    pub fn take(&self) {}\n}\n",
        ),
        ("src/caller.rs", "pub fn caller() {\n    take();\n}\n"),
    ];
    assert_eq!(rust_call(&files, "src/caller.rs", "take()", "take"), None);
}
