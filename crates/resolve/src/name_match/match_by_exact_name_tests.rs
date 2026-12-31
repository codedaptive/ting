// codechi:test rit
//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use crate::name_match::ExactNameMemo;
use super::match_by_exact_name;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn func(id: &str, name: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        line,
    )
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    match_by_exact_name(r, &context_of(nodes), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| {
        assert_eq!(m.resolved_by, ResolvedBy::ExactMatch);
        (m.target_node_id, m.confidence)
    })
}

fn lexical_reach_nodes(file: &str, language: Language) -> Vec<Node> {
    let mut outer = node("outer", NodeKind::Function, "outer", "outer", file, language, 1);
    outer.end_line = 10;
    let mut nested = node(
        "nested", NodeKind::Function, "join", "outer::join", file, language, 2,
    );
    nested.end_line = 4;
    vec![outer, nested]
}

fn lexical_reach_typescript_local_variable_nodes() -> Vec<Node> {
    let mut run = func("run", "run", "a.ts", Language::Typescript, 1);
    run.end_line = 10;
    let buffer = node(
        "buffer", NodeKind::Variable, "buffer", "run::buffer", "a.ts", Language::Typescript, 3,
    );
    vec![run, buffer]
}

#[test]
fn lexical_reach_typescript_rejects_local_variable_from_outside() {
    // fork name-matcher.ts:14655-14656 and :1773-1778: a body-local variable belongs to that body.
    let r = uref("caller", "buffer", EdgeKind::References.into(), "a.ts", Language::Typescript, 20);
    assert_eq!(target(&r, lexical_reach_typescript_local_variable_nodes()), None);
}

#[test]
fn lexical_reach_typescript_keeps_local_variable_inside_function() {
    // fork name-matcher.ts:14655-14656 and :1773-1778: a body-local variable belongs to that body.
    let r = uref("caller", "buffer", EdgeKind::References.into(), "a.ts", Language::Typescript, 5);
    assert_eq!(
        target(&r, lexical_reach_typescript_local_variable_nodes()).map(|(id, _)| id),
        Some("buffer".into())
    );
}

#[test]
fn lexical_reach_swift_rejects_nested_function_from_outside() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.swift", Language::Swift, 20);
    assert_eq!(target(&r, lexical_reach_nodes("a.swift", Language::Swift)), None);
}

#[test]
fn lexical_reach_python_rejects_nested_function_from_outside() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.py", Language::Python, 20);
    assert_eq!(target(&r, lexical_reach_nodes("a.py", Language::Python)), None);
}

#[test]
fn lexical_reach_prefers_reachable_namesake_over_same_file_nested_function() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.py", Language::Python, 20);
    let mut nodes = lexical_reach_nodes("a.py", Language::Python);
    nodes.push(func("top", "join", "b.py", Language::Python, 1));
    assert_eq!(target(&r, nodes).map(|(id, _)| id), Some("top".into()));
}

#[test]
fn lexical_reach_keeps_nested_function_inside_outer() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.swift", Language::Swift, 5);
    assert_eq!(
        target(&r, lexical_reach_nodes("a.swift", Language::Swift)).map(|(id, _)| id),
        Some("nested".into())
    );
}

#[test]
fn lexical_reach_keeps_c_nested_function_from_outside() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.c", Language::C, 20);
    assert_eq!(
        target(&r, lexical_reach_nodes("a.c", Language::C)).map(|(id, _)| id),
        Some("nested".into())
    );
}

/// Fork name-matcher.ts:14667-14670 and :4141 keep an exported Go name from another directory.
#[test]
fn zut_go_exported_foreign_node_remains_visible() {
    let r = uref("caller", "Node", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let foreign = node(
        "foreign", NodeKind::Struct, "Node", "main::Node", "_examples/custom-handler/main.go", Language::Go, 3,
    );
    assert_eq!(target(&r, vec![foreign]).map(|(id, _)| id), Some("foreign".into()));
}

#[test]
fn zut_cpp_ranking_objc_reference_resolves_c_typedef_before_struct() {
    let path = "src/extra/fts3/fts3_tokenizer.h";
    let mut typedef = node("typedef", NodeKind::TypeAlias, "sqlite3_tokenizer", "sqlite3_tokenizer", path, Language::C, 48);
    typedef.is_exported = Some(false);
    let mut structure = node("struct", NodeKind::Struct, "sqlite3_tokenizer", "sqlite3_tokenizer", path, Language::C, 146);
    structure.is_exported = Some(false);
    let r = uref("struct:FMDBTokenizer", "sqlite3_tokenizer", EdgeKind::References.into(), "src/extra/fts3/FMDatabase+FTS3.m", Language::Objc, 28);
    assert_eq!(target(&r, vec![typedef, structure]), Some(("typedef".into(), 0.7)));
}

#[test]
fn zut_exact_name_family_objc_reference_to_c_header_declaration_gets_point_nine() {
    let r = uref(
        "struct:Holder", "tokenizer", EdgeKind::References.into(), "src/Holder.m", Language::Objc, 28,
    );
    let declaration = node(
        "c-type", NodeKind::TypeAlias, "tokenizer", "tokenizer", "include/tokenizer.h", Language::C, 48,
    );
    assert_eq!(target(&r, vec![declaration]), Some(("c-type".into(), 0.9)));
}

#[test]
fn zut_exact_name_family_objc_call_to_python_candidate_gets_half() {
    let r = call("process", "src/Holder.m", Language::Objc);
    let declaration = func("python-function", "process", "src/process.py", Language::Python, 1);
    assert_eq!(target(&r, vec![declaration]), Some(("python-function".into(), 0.5)));
}

#[test]
fn a_lone_candidate_resolves_at_point_nine() {
    let got = target(
        &call("myFunction", "main.ts", Language::Typescript),
        vec![func("f", "myFunction", "test.ts", Language::Typescript, 10)],
    );
    assert_eq!(got, Some(("f".into(), 0.9)));
}

#[test]
fn a_lone_cross_language_candidate_gets_half() {
    let got = target(
        &call("go", "a.ts", Language::Typescript),
        vec![func("f", "go", "x.py", Language::Python, 1)],
    );
    assert_eq!(got, Some(("f".into(), 0.5)));
}

#[test]
fn no_candidate_resolves_to_nothing() {
    assert_eq!(
        target(&call("go", "a.ts", Language::Typescript), vec![]),
        None
    );
}

#[test]
fn import_nodes_are_never_candidates() {
    let import = node(
        "i",
        NodeKind::Import,
        "react",
        "a.ts::react",
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        target(&call("react", "b.ts", Language::Typescript), vec![import]),
        None
    );
}

/// The trait sits in the reference's own file: a bare Rust name reaches only what is in scope there.
#[test]
fn an_inheritance_reference_needs_a_type() {
    let r = uref(
        "c",
        "Error",
        EdgeKind::Extends.into(),
        "a.rs",
        Language::Rust,
        1,
    );
    let variant = node(
        "v",
        NodeKind::EnumMember,
        "Error",
        "a.rs::E::Error",
        "a.rs",
        Language::Rust,
        3,
    );
    assert_eq!(target(&r, vec![variant.clone()]), None);
    let class = node(
        "t",
        NodeKind::Trait,
        "Error",
        "a.rs::Error",
        "a.rs",
        Language::Rust,
        1,
    );
    assert_eq!(target(&r, vec![variant, class]), Some(("t".into(), 0.9)));
}

#[test]
fn an_imports_reference_never_targets_a_member() {
    let r = uref(
        "c",
        "path",
        EdgeKind::Imports.into(),
        "a.ts",
        Language::Typescript,
        1,
    );
    let prop = node(
        "p",
        NodeKind::Property,
        "path",
        "b.ts::I::path",
        "b.ts",
        Language::Typescript,
        2,
    );
    assert_eq!(target(&r, vec![prop]), None);
}

#[test]
fn zut_exact_name_family_a_value_reference_stays_in_its_language_family() {
    let r = uref(
        "c",
        "go",
        ReferenceKind::FunctionRef,
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(
        target(&r, vec![func("py", "go", "x.py", Language::Python, 1)]),
        None
    );
    // TypeScript and JavaScript share a family, so a lone JavaScript candidate scores 0.9.
    assert_eq!(
        target(&r, vec![func("js", "go", "x.js", Language::Javascript, 1)]),
        Some(("js".into(), 0.9))
    );
}

#[test]
fn a_same_file_definition_among_several_gets_point_nine() {
    let nodes = vec![
        func("far", "go", "z/other.py", Language::Python, 1),
        func("own", "go", "a/me.py", Language::Python, 1),
    ];
    assert_eq!(
        target(&call("go", "a/me.py", Language::Python), nodes),
        Some(("own".into(), 0.9))
    );
}

#[test]
fn the_callers_own_copy_gets_point_eight() {
    let mk = |id: &str, file: &str| {
        node(
            id,
            NodeKind::Function,
            "go",
            "flymod::go",
            file,
            Language::C,
            1,
        )
    };
    let nodes = vec![mk("a", "p/q/r/s/t/u/v0/m.c"), mk("b", "p/q/r/s/t/u/v1/m.c")];
    assert_eq!(
        target(&call("go", "p/q/r/s/t/u/v1/main.c", Language::C), nodes),
        Some(("b".into(), 0.8))
    );
}

#[test]
fn a_near_directory_gets_point_seven_and_a_far_one_point_four() {
    let near = vec![
        func("a", "go", "apps/a/s.py", Language::Python, 1),
        func("b", "go", "apps/b/s.py", Language::Python, 1),
    ];
    let (_, confidence) = target(&call("go", "apps/a/h.py", Language::Python), near).unwrap();
    assert_eq!(confidence, 0.7);
    let far = vec![
        func("a", "go", "x/s.py", Language::Python, 1),
        func("b", "go", "y/s.py", Language::Python, 1),
    ];
    let (_, confidence) = target(&call("go", "q/h.py", Language::Python), far).unwrap();
    assert_eq!(confidence, 0.4);
}

#[test]
fn more_candidates_than_the_ceiling_decline() {
    let many = |n: usize| {
        (0..n)
            .map(|i| {
                func(
                    &format!("m{i}"),
                    "render",
                    &format!("t/w{i}.js"),
                    Language::Javascript,
                    1,
                )
            })
            .collect()
    };
    assert_eq!(
        target(
            &call("render", "t/caller.js", Language::Javascript),
            many(501)
        ),
        None
    );
    assert!(target(
        &call("render", "t/caller.js", Language::Javascript),
        many(500)
    )
    .is_some());
}

/// A Rust file of a std-named `Pool::len` (line 3) and a caller on line 5 holding the chain `expr`, with `pool`
/// declared nowhere. The reference names `len` at the column where `expr` writes it.
fn chained_len(expr: &str) -> (::resolve_base::context::MemoryContext, UnresolvedRef) {
    let prefix = "pub fn caller() -> Option<usize> { ";
    let source = format!(
        "pub struct Pool;\nimpl Pool {{\n    pub fn len(&self) -> usize {{ 0 }}\n}}\n{prefix}{expr} }}\n"
    );
    let mut ctx = ::resolve_base::context::MemoryContext::default();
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
    let mut r = uref(
        "caller",
        "len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        5,
    );
    r.column = u32::try_from(prefix.len() + expr.find("len").unwrap()).unwrap();
    (ctx, r)
}

fn chained_len_target(expr: &str) -> Option<String> {
    let (ctx, r) = chained_len(expr);
    match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id)
}

#[test]
fn u3_review_whitespace_exact_rejects_a_std_namesake_behind_a_spaced_unknown_factory_return() {
    // fork name-matcher.ts:5897 and :5927-5953: `pool() ? .len()` names no receiver word, so the std-named `len` of
    // `Pool` is no candidate. `pool` is declared nowhere, so no factory return vouches for it either.
    assert_eq!(chained_len_target("pool() ? .len()"), None);
}

#[test]
fn u3_review_whitespace_exact_keeps_the_unspaced_chain_as_its_control() {
    // Control, fork name-matcher.ts:5897 and :5979: `pool()?.len()` names `pool`, which shares Pool's word, so
    // Pool's `len` stays the candidate.
    assert_eq!(
        chained_len_target("pool()?.len()"),
        Some("len-method".to_string())
    );
}

/// Fork name-matcher.ts:14703-14704 and :14743-14745 (isCrossFileReachable :2122-2142): the one candidate, or the
/// ranked winner, in a sealed module (an import, no export) leaves the call unresolved; the far runner-up, exported,
/// is not promoted. The same files with an export in `src/near.js` resolve to it.
#[test]
fn a_winner_in_a_sealed_module_is_rejected_without_promoting_a_runner_up() {
    let sealed = "import x from 'external';\nfunction helper() {}\n";
    let open = "import x from 'external';\nfunction helper() {}\nexport { helper };\n";
    let rows: [(&str, &str, bool, Option<&str>); 4] = [
        ("the one candidate, sealed", sealed, false, None),
        ("the one candidate, exporting", open, false, Some("near")),
        ("the best match, sealed", sealed, true, None),
        ("the best match, exporting", open, true, Some("near")),
    ];
    for (label, near_text, with_far, expected) in rows {
        let mut ctx = ::resolve_base::context::MemoryContext::default();
        ctx.add_file("src/use.js", "function run(){ helper() }\n");
        ctx.add_file("src/near.js", near_text);
        ctx.add_node(func("near", "helper", "src/near.js", Language::Javascript, 2));
        if with_far {
            ctx.add_file("lib/far/other.js", "export function helper() {}\n");
            let mut far = func("far", "helper", "lib/far/other.js", Language::Javascript, 1);
            far.is_exported = Some(true);
            ctx.add_node(far);
        }
        let mut r = call("helper", "src/use.js", Language::Javascript);
        r.line = 1;
        r.column = 16;
        let got = match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
        assert_eq!(got.map(|m| m.target_node_id).as_deref(), expected, "{label}");
    }
}

/// Fork name-matcher.ts:14681-14683: an `imports` reference keeps a candidate in a sealed module only in its own file.
#[test]
fn an_imports_reference_skips_a_sealed_module_candidate() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("play/test.js", "import x from 'external';\nconst vite = x();\n");
    ctx.add_node(node("local", NodeKind::Constant, "vite", "vite", "play/test.js", Language::Javascript, 2));
    let mut exported = node("pkg", NodeKind::Constant, "vite", "vite", "packages/vite/index.js", Language::Javascript, 1);
    exported.is_exported = Some(true);
    ctx.add_node(exported);
    let r = uref("caller", "vite", EdgeKind::Imports.into(), "play/other.js", Language::Javascript, 1);
    let got = match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
    assert_eq!(got.map(|m| m.target_node_id).as_deref(), Some("pkg"));
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:14667-14670 and :4141 drop an unexported Go name in another directory before ranking.
    #[test]
    fn zit_go_unexported_foreign_node_yields_to_same_package_node() {
        let mut ctx = ::resolve_base::context::MemoryContext::default();
        ctx.add_file("mux.go", "package chi\n\nfunc route() { var n node; _ = n }\n");
        ctx.add_file("tree.go", "package chi\n\ntype node struct{}\n");
        ctx.add_file("_examples/custom-handler/main.go", "package main\n\ntype node struct{}\n");
        ctx.add_node(node(
            "foreign", NodeKind::Struct, "node", "main::node", "_examples/custom-handler/main.go", Language::Go, 3,
        ));
        ctx.add_node(node("own", NodeKind::Struct, "node", "chi::node", "tree.go", Language::Go, 3));
        let r = uref("caller", "node", EdgeKind::References.into(), "mux.go", Language::Go, 3);
        assert_eq!(
            match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id),
            Some("own".into())
        );
    }
}
