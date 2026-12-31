// codechi:test rit
//! The fuzzy last resort (fork `matchFuzzy`; fuzzy-lexical-reach.test.ts's direct cases, and its Swift and
//! Objective-C filters).

use super::match_fuzzy::match_fuzzy;
use ::resolve_base::context::MemoryContext;
use crate::driver::go::GoMemo;
use crate::name_match::ExactNameMemo;
use crate::rust::RustMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

fn at(
    id: &str,
    kind: NodeKind,
    qn: &str,
    file: &str,
    start: u32,
    end: u32,
    language: Language,
) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(id, kind, name, qn, file, language, start);
    n.end_line = end;
    n
}

fn call(name: &str, file: &str, line: u32, language: Language) -> UnresolvedRef {
    uref(
        "f:caller",
        name,
        EdgeKind::Calls.into(),
        file,
        language,
        line,
    )
}

fn target(r: &UnresolvedRef, ctx: &MemoryContext) -> Option<String> {
    match_fuzzy(r, ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id)
}

/// fuzzy-lexical-reach.test.ts: `build.ts` nests a `resolve` closure in `build`; `PluginContainer` has a method.
fn vite() -> (Node, Node, Node) {
    let ts = Language::Typescript;
    (
        at(
            "f:build",
            NodeKind::Function,
            "build",
            "build.ts",
            1,
            40,
            ts,
        ),
        at(
            "f:build.resolve",
            NodeKind::Function,
            "build::resolve",
            "build.ts",
            10,
            12,
            ts,
        ),
        at(
            "m:resolve",
            NodeKind::Method,
            "PluginContainer::resolve",
            "pluginContainer.ts",
            5,
            9,
            ts,
        ),
    )
}

#[test]
fn declines_the_sole_candidate_when_it_is_a_closure_the_call_cannot_reach() {
    let (container, closure, _) = vite();
    let ctx = context_of(vec![container, closure]);
    assert_eq!(
        target(
            &call("resolve", "vite.config.js", 3, Language::Typescript),
            &ctx
        ),
        None
    );
}

#[test]
fn still_resolves_the_sole_candidate_from_inside_its_container() {
    let (container, closure, _) = vite();
    let ctx = context_of(vec![container, closure]);
    let got = target(&call("resolve", "build.ts", 20, Language::Typescript), &ctx);
    assert_eq!(got.as_deref(), Some("f:build.resolve"));
}

#[test]
fn does_not_let_the_unreachable_closure_drop_out_and_leave_the_method_as_a_unique_match() {
    let (container, closure, method) = vite();
    let ctx = context_of(vec![container, closure, method]);
    assert_eq!(
        target(
            &call("resolve", "vite.config.js", 3, Language::Typescript),
            &ctx
        ),
        None
    );
}

#[test]
fn trusts_no_nesting_in_c_where_a_nested_function_is_an_extraction_artifact() {
    let (mut container, mut closure, _) = vite();
    container.language = Language::C;
    container.file_path = "pid.c".into();
    closure.id = "f:c".into();
    closure.language = Language::C;
    closure.file_path = "pid.c".into();
    let ctx = context_of(vec![container, closure]);
    let got = target(&call("resolve", "core.c", 3, Language::C), &ctx);
    assert_eq!(got.as_deref(), Some("f:c"));
}

#[test]
fn resolves_a_lone_reachable_method_as_before() {
    let (_, _, method) = vite();
    let ctx = context_of(vec![method]);
    let got = match_fuzzy(
        &call("resolve", "vite.config.js", 3, Language::Typescript),
        &ctx,
        &RustMemo::default(),
        &ExactNameMemo::default(),
        &GoMemo::default(),
    );
    assert_eq!(
        got.as_ref().map(|m| m.target_node_id.as_str()),
        Some("m:resolve")
    );
    assert_eq!(
        got.as_ref().map(|m| (m.confidence, m.resolved_by)),
        Some((0.5, ResolvedBy::Fuzzy))
    );
}

/// Each row: a reference, the candidates, and the target with its confidence. The reference's own language is
/// preferred; else the lone candidate is taken at 0.5 inside the reference's language family and 0.3 outside it
/// (fork name-matcher.ts:32205-32209).
#[test]
fn the_own_language_is_preferred_and_another_scores_0_5_in_the_family_and_0_3_outside_it() {
    let fun = |id: &str, file: &str, language| at(id, NodeKind::Function, "flush", file, 1, 3, language);
    let rows: [(&str, UnresolvedRef, Vec<Node>, Option<(&str, f64)>); 4] = [
        (
            "a Swift call takes the Swift function over the Objective-C one",
            call("flush", "App/Main.swift", 9, Language::Swift),
            vec![fun("s", "App/Log.swift", Language::Swift), fun("o", "Lib/Log.m", Language::Objc)],
            Some(("s", 0.5)),
        ),
        (
            "Objective-C shares Swift's native family",
            call("flush", "App/Main.swift", 9, Language::Swift),
            vec![fun("o", "Lib/Log.m", Language::Objc)],
            Some(("o", 0.5)),
        ),
        (
            "CFQuery is its own family, apart from CFML",
            call("flush", "q/report.cfm", 4, Language::Cfquery),
            vec![fun("c", "lib/Log.cfc", Language::Cfml)],
            Some(("c", 0.3)),
        ),
        (
            "Lua is its own family, apart from Python",
            call("flush", "init.lua", 4, Language::Lua),
            vec![fun("p", "log.py", Language::Python)],
            Some(("p", 0.3)),
        ),
    ];
    for (label, r, nodes, expected) in rows {
        let ctx = context_of(nodes);
        let got = match_fuzzy(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence));
        assert_eq!(got, expected, "{label}");
    }
}

/// Fork name-matcher.ts:32193 (`isCrossFileReachable` on the one survivor): a lone TypeScript function in another
/// file is taken when its module exports it, and declined when its file is a sealed module.
#[test]
fn a_lone_candidate_in_a_sealed_module_of_another_file_is_declined() {
    let rows: [(&str, &str, Option<&str>); 2] = [
        ("a sealed module", "import x from 'y';\nfunction f() {}\n", None),
        ("a module that exports it", "import x from 'y';\nfunction f() {}\nexport { f };\n", Some("f")),
    ];
    for (label, text, expected) in rows {
        let mut ctx = context_of(vec![at("f", NodeKind::Function, "f", "m.ts", 2, 2, Language::Typescript)]);
        ctx.add_file("m.ts", text);
        let got = target(&call("f", "use.ts", 9, Language::Typescript), &ctx);
        assert_eq!(got.as_deref(), expected, "{label}");
    }
}

/// Fork name-matcher.ts:32147: an unnamed Dart extension candidate is refused whatever the reference's language; a
/// named one is kept.
#[test]
fn refuses_unnamed_dart_extensions_but_keeps_named_extensions() {
    let rows = [
        ("named", "extension ColorX on Color {}\n", Some("extension")),
        ("unnamed", "extension on Color {}\n", None),
    ];
    for (label, source, expected) in rows {
        let mut ctx = context_of(vec![at("extension", NodeKind::Class, "ColorX", "color.dart", 1, 1, Language::Dart)]);
        ctx.add_file("color.dart", source);
        let got = target(&call("ColorX", "main.lua", 1, Language::Lua), &ctx);
        assert_eq!(got.as_deref(), expected, "{label}");
    }
}

#[test]
fn only_a_function_method_or_class_and_never_a_method_for_an_instantiation() {
    let st = at(
        "st",
        NodeKind::Struct,
        "Point",
        "App/Point.swift",
        1,
        3,
        Language::Swift,
    );
    assert_eq!(
        target(
            &call("Point", "App/Main.swift", 9, Language::Swift),
            &context_of(vec![st])
        ),
        None
    );
    let m = at(
        "m",
        NodeKind::Method,
        "Box::Point",
        "App/Box.swift",
        1,
        3,
        Language::Swift,
    );
    let made = uref(
        "f:caller",
        "Point",
        EdgeKind::Instantiates.into(),
        "App/Main.swift",
        Language::Swift,
        9,
    );
    assert_eq!(target(&made, &context_of(vec![m])), None);
}

#[test]
fn a_lone_candidate_another_file_cannot_name_is_declined() {
    let mut f = at(
        "f",
        NodeKind::Function,
        "apply",
        "App/Prefs.swift",
        1,
        3,
        Language::Swift,
    );
    f.visibility = Some(Visibility::Private);
    let ctx = context_of(vec![f]);
    assert_eq!(
        target(&call("apply", "App/Editor.swift", 9, Language::Swift), &ctx),
        None
    );
    assert_eq!(
        target(&call("apply", "App/Prefs.swift", 9, Language::Swift), &ctx).as_deref(),
        Some("f")
    );
}

#[test]
fn a_swift_bare_call_never_reaches_another_types_method() {
    let mut ctx = context_of(vec![
        at(
            "m",
            NodeKind::Method,
            "Cache::evict",
            "App/Cache.swift",
            2,
            4,
            Language::Swift,
        ),
        at(
            "c",
            NodeKind::Class,
            "Cache",
            "App/Cache.swift",
            1,
            5,
            Language::Swift,
        ),
        at(
            "v",
            NodeKind::Class,
            "View",
            "App/View.swift",
            1,
            5,
            Language::Swift,
        ),
        at(
            "f:caller",
            NodeKind::Method,
            "View::draw",
            "App/View.swift",
            2,
            4,
            Language::Swift,
        ),
    ]);
    ctx.add_file(
        "App/View.swift",
        "class View {\n    func draw() {\n        evict()\n    }\n}\n",
    );
    let mut r = call("evict", "App/View.swift", 3, Language::Swift);
    r.column = 8;
    assert_eq!(target(&r, &ctx), None);
}

#[test]
fn an_objc_c_call_never_names_a_method() {
    let mut ctx = context_of(vec![at(
        "m",
        NodeKind::Method,
        "SDLoader::completionHandler",
        "SD/SDLoader.m",
        3,
        5,
        Language::Objc,
    )]);
    ctx.add_file(
        "SD/Use.m",
        "void run(void) {\n  completionHandler(nil, image);\n}\n",
    );
    let mut r = call("completionHandler", "SD/Use.m", 2, Language::Objc);
    r.column = 2;
    assert_eq!(target(&r, &ctx), None);
}

/// A Rust file of a std-named `Pool::len` (line 3) and a caller on line 5 holding the chain `expr`, with `pool`
/// declared nowhere. The reference names `len` at the column where `expr` writes it.
fn chained_len(expr: &str) -> (MemoryContext, UnresolvedRef) {
    let prefix = "pub fn caller() -> Option<usize> { ";
    let source = format!(
        "pub struct Pool;\nimpl Pool {{\n    pub fn len(&self) -> usize {{ 0 }}\n}}\n{prefix}{expr} }}\n"
    );
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib.rs", &source);
    ctx.add_node(node(
        "len-method",
        NodeKind::Method,
        "len",
        "Pool::len",
        "src/lib.rs",
        Language::Rust,
        3,
    ));
    let mut r = call("len", "src/lib.rs", 5, Language::Rust);
    r.column = u32::try_from(prefix.len() + expr.find("len").unwrap()).unwrap();
    (ctx, r)
}

fn chained_len_target(expr: &str) -> Option<String> {
    let (ctx, r) = chained_len(expr);
    target(&r, &ctx)
}

#[test]
fn u3_review_whitespace_fuzzy_rejects_a_std_namesake_behind_a_spaced_unknown_factory_return() {
    // fork name-matcher.ts:5897 and :5927-5953 (the shape the fuzzy filter reads, rustGoShape at 29161-29206): the
    // spaced `pool() ? .len()` names no receiver word, so the std-named `Pool::len` is no unique survivor.
    assert_eq!(chained_len_target("pool() ? .len()"), None);
}

#[test]
fn u3_review_whitespace_fuzzy_keeps_the_unspaced_chain_as_its_control() {
    // Control, fork name-matcher.ts:5897 and :5979: `pool()?.len()` names `pool`, which shares Pool's word, so the
    // lone candidate survives.
    assert_eq!(
        chained_len_target("pool()?.len()"),
        Some("len-method".to_string())
    );
}

/// Each row: a reference, the nodes and files it sees, and the target with its confidence. Names fold ASCII case for
/// the seven languages of `is_case_insensitive_language` (fork CASE_INSENSITIVE_LANGUAGES, name-matcher.ts:4302;
/// :32091-32094, :32139; fuzzy-case-sensitivity.test.ts), of which the rows test PHP and CFML, and a bare CFML call
/// in a component reaches only its own component's methods or its parents' (:32109, :32152).
#[test]
fn names_fold_case_only_where_the_language_does_and_a_bare_cfml_call_keeps_its_component_scope() {
    let cfml_method = |id: &str, qn: &str, file: &str| at(id, NodeKind::Method, qn, file, 3, 9, Language::Cfml);
    let rows: [(&str, UnresolvedRef, Vec<Node>, Vec<(&str, &str)>, Option<(&str, f64)>); 4] = [
        (
            "a .cfm template's bare call reaches FW/1's buildURL",
            call("buildUrl", "examples/qBall/layouts/default.cfm", 14, Language::Cfml),
            vec![cfml_method("one::buildURL", "one::buildURL", "framework/one.cfc")],
            vec![],
            Some(("one::buildURL", 0.5)),
        ),
        (
            "a .cfc component's bare call never reaches an unrelated component's method",
            call("helper", "Main.cfc", 2, Language::Cfml),
            vec![cfml_method("Other::Helper", "Other::Helper", "Other.cfc")],
            vec![("Main.cfc", "<cfcomponent>\n<cfset x = helper()>\n</cfcomponent>\n")],
            None,
        ),
        (
            "a case-sensitive language's bytes is no Bytes",
            call("bytes", "App/Main.swift", 9, Language::Swift),
            vec![at("Bytes", NodeKind::Function, "Bytes", "App/Bytes.swift", 1, 3, Language::Swift)],
            vec![],
            None,
        ),
        (
            "a PHP formatprice calls FormatPrice",
            call("formatprice", "cart.php", 4, Language::Php),
            vec![at("FormatPrice", NodeKind::Function, "FormatPrice", "helpers.php", 1, 3, Language::Php)],
            vec![],
            Some(("FormatPrice", 0.5)),
        ),
    ];
    for (label, r, nodes, files, expected) in rows {
        let mut ctx = context_of(nodes);
        for (path, source) in files {
            ctx.add_file(path, source);
        }
        let got = match_fuzzy(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
        assert_eq!(
            got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence)),
            expected,
            "{label}"
        );
    }
}
