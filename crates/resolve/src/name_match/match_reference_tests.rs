// codechi:test rit
//! Port of resolution.test.ts "Name Matcher" and "Ubiquitous-name ceiling" cases, over `MemoryContext`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn call(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, line)
}

fn method(
    id: &str,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, NodeKind::Method, name, qualified, file, language, line)
}

fn answer(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, ResolvedBy, f64)> {
    match_reference(r, &context_of(nodes), &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

#[test]
fn matches_an_exact_name_reference() {
    let f = node(
        "func:test.ts:myFunction:10",
        NodeKind::Function,
        "myFunction",
        "test.ts::myFunction",
        "test.ts",
        Language::Typescript,
        10,
    );
    let got = answer(
        &call("myFunction", "main.ts", Language::Typescript, 5),
        vec![f],
    )
    .unwrap();
    assert_eq!(
        (got.0.as_str(), got.1),
        ("func:test.ts:myFunction:10", ResolvedBy::ExactMatch)
    );
}

#[test]
fn prefers_the_same_module_over_a_cross_module_match() {
    let navigate = |app: &str, line| {
        let file = format!("apps/{app}/src/server.py");
        node(
            &format!("func:{file}:navigate:{line}"),
            NodeKind::Function,
            "navigate",
            &format!("{file}::navigate"),
            &file,
            Language::Python,
            line,
        )
    };
    let r = call("navigate", "apps/app_a/src/handler.py", Language::Python, 5);
    let got = answer(&r, vec![navigate("app_b", 15), navigate("app_a", 10)]).unwrap();
    assert_eq!(
        (got.0.as_str(), got.1),
        (
            "func:apps/app_a/src/server.py:navigate:10",
            ResolvedBy::ExactMatch
        )
    );
}

#[test]
fn lowers_confidence_for_cross_module_exact_matches() {
    let navigate = |app: &str| {
        let file = format!("apps/{app}/src/server.py");
        node(
            &format!("func:{file}"),
            NodeKind::Function,
            "navigate",
            &format!("{file}::navigate"),
            &file,
            Language::Python,
            10,
        )
    };
    let r = call("navigate", "apps/app_a/src/handler.py", Language::Python, 5);
    let got = answer(&r, vec![navigate("app_b"), navigate("app_c")]).unwrap();
    assert!(got.2 <= 0.4, "{}", got.2);
}

#[test]
fn matches_qualified_name_references() {
    let nodes = vec![
        node(
            "class:user.ts:User:5",
            NodeKind::Class,
            "User",
            "user.ts::User",
            "user.ts",
            Language::Typescript,
            5,
        ),
        method(
            "method:user.ts:User.save:15",
            "save",
            "user.ts::User::save",
            "user.ts",
            Language::Typescript,
            15,
        ),
    ];
    let got = answer(
        &call("User.save", "main.ts", Language::Typescript, 5),
        nodes,
    )
    .unwrap();
    assert_eq!(got.0, "method:user.ts:User.save:15");
}

fn many_methods(n: usize, name: &str) -> Vec<Node> {
    (0..n)
        .map(|i| {
            method(
                &format!("method:widget{i}.js"),
                name,
                &format!("widget{i}.js::Widget{i}::{name}"),
                &format!("static/theme/widget{i}.js"),
                Language::Javascript,
                1,
            )
        })
        .collect()
}

#[test]
fn declines_a_method_call_above_the_ceiling() {
    let r = call(
        "widget.init",
        "static/theme/caller.js",
        Language::Javascript,
        2,
    );
    assert_eq!(answer(&r, many_methods(501, "init")), None);
}

#[test]
fn declines_a_bare_exact_name_ref_above_the_ceiling() {
    let r = call("render", "static/theme/caller.js", Language::Javascript, 2);
    assert_eq!(answer(&r, many_methods(501, "render")), None);
}

#[test]
fn still_resolves_a_same_file_definition_above_the_ceiling() {
    let mut nodes = many_methods(501, "init");
    nodes.push(node(
        "class:caller.js:Widgetly",
        NodeKind::Class,
        "Widgetly",
        "static/theme/caller.js::Widgetly",
        "static/theme/caller.js",
        Language::Javascript,
        1,
    ));
    nodes.push(method(
        "method:caller.js:Widgetly.init",
        "init",
        "static/theme/caller.js::Widgetly::init",
        "static/theme/caller.js",
        Language::Javascript,
        2,
    ));
    let r = call(
        "Widgetly.init",
        "static/theme/caller.js",
        Language::Javascript,
        6,
    );
    assert_eq!(
        answer(&r, nodes).unwrap().0,
        "method:caller.js:Widgetly.init"
    );
}

#[test]
fn still_scores_normally_just_below_the_ceiling() {
    let mut nodes = many_methods(499, "update");
    nodes[0].id = "method:app".into();
    nodes[0].qualified_name = "static/theme/app/widget.js::Widget0::update".into();
    nodes[0].file_path = "static/theme/app/widget.js".into();
    let r = call(
        "update",
        "static/theme/app/caller.js",
        Language::Javascript,
        2,
    );
    assert_eq!(answer(&r, nodes).unwrap().0, "method:app");
}

#[test]
fn does_not_bind_a_foreign_language_name_collision() {
    let nodes = vec![
        node(
            "py:class",
            NodeKind::Class,
            "ForeignThing",
            "foreign.py::ForeignThing",
            "foreign.py",
            Language::Python,
            1,
        ),
        node(
            "py:fn",
            NodeKind::Function,
            "mystery",
            "foreign.py::mystery",
            "foreign.py",
            Language::Python,
            3,
        ),
    ];
    let new = uref(
        "build",
        "ForeignThing",
        EdgeKind::Instantiates.into(),
        "caller.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(answer(&new, nodes.clone()), None);
    assert_eq!(
        answer(&call("mystery", "Caller.swift", Language::Swift, 1), nodes),
        None
    );
}

#[test]
fn a_type_never_inherits_from_itself() {
    let class = node(
        "c",
        NodeKind::Class,
        "Same",
        "a.ts::Same",
        "a.ts",
        Language::Typescript,
        1,
    );
    let r = uref(
        "c",
        "Same",
        EdgeKind::Extends.into(),
        "a.ts",
        Language::Typescript,
        1,
    );
    assert_eq!(answer(&r, vec![class]), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn swift_chained_and_member_calls_go_through_the_receiver_strategies() {
    use ::resolve_base::context::ResolutionContext;
    use crate::test_support::swift_project;
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "final class Reader {\n    func read() -> Int { 0 }\n}\nfinal class Tape {\n    func read() -> Int { 1 }\n}\n",
    )]);
    let reached = |name: &str| {
        let r = call(name, "Sources/A/Use.swift", Language::Swift, 1);
        match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new()).map(|m| {
            (
                ctx.get_node_by_id(&m.target_node_id)
                    .unwrap()
                    .qualified_name,
                m.resolved_by,
                m.confidence,
            )
        })
    };
    assert_eq!(
        reached("Tape().read"),
        Some(("Tape::read".into(), ResolvedBy::InstanceMethod, 0.85))
    );
    assert_eq!(
        reached("tape.read"),
        Some(("Tape::read".into(), ResolvedBy::InstanceMethod, 0.8))
    );
    assert_eq!(
        reached("Reader.read"),
        Some(("Reader::read".into(), ResolvedBy::QualifiedName, 0.85))
    );
}

#[test]
fn another_language_keeps_the_class_method_match() {
    let nodes = vec![
        node(
            "c",
            NodeKind::Class,
            "User",
            "user.ts::User",
            "user.ts",
            Language::Typescript,
            1,
        ),
        method(
            "s",
            "save",
            "user.ts::User::save",
            "user.ts",
            Language::Typescript,
            2,
        ),
    ];
    let got = answer(
        &call("User.save", "main.ts", Language::Typescript, 1),
        nodes.clone(),
    );
    assert_eq!(got, Some(("s".into(), ResolvedBy::QualifiedName, 0.85)));
    // Fork name-matcher.ts:25243-25292: `user.save` is a guess through the class its capitalized receiver names.
    assert_eq!(
        answer(
            &call("user.save", "main.ts", Language::Typescript, 1),
            nodes
        ),
        Some(("s".into(), ResolvedBy::InstanceMethod, 0.8))
    );
}

// Fork name-matcher.ts:24834: a JS-family receiver declaration reaches its type's method.
#[test]
fn zut_js_match_receiver_routes_typed_calls_to_instance_methods() {
    use ::resolve_base::context::MemoryContext;
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.js", "const expansion = new SemanticExpansionController();\nexpansion.intent(c);");
        ctx.add_node(method("intent", "intent", "SemanticExpansionController::intent", "semantic-zoom.mjs", Language::Javascript, 2));
        let r = call("expansion.intent", "use.js", language, 2);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("intent".into(), ResolvedBy::InstanceMethod, 0.9)), "{language:?}");
    }
}

// Fork name-matcher.ts:24479,24834: a browser host global the file uses only as a receiver calls the browser's
// object, never a project class of the same name, while a typed local in the same file reaches its type's method.
#[test]
fn zut_js_host_global_called_only_as_receiver_takes_no_project_class() {
    use ::resolve_base::context::MemoryContext;
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", "let router: Router;\nrouter.back();\nhistory.back();");
    ctx.add_node(method("back", "back", "Router::back", "router.ts", Language::Typescript, 2));
    ctx.add_node(node("history", NodeKind::Class, "history", "history", "nav.ts", Language::Typescript, 1));
    ctx.add_node(method("history-back", "back", "history::back", "nav.ts", Language::Typescript, 2));
    let run = |name, line| match_reference(&call(name, "use.ts", Language::Typescript, line), &ctx,
        &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
    assert_eq!(run("router.back", 2), Some(("back".into(), ResolvedBy::InstanceMethod, 0.9)));
    assert_eq!(run("history.back", 3), None);
}

// Fork name-matcher.ts:4387-4406 counts `history:` as binding the name, so :24479 does not fire; the annotation types
// it (:22781) and its type's method answers (:24834).
#[test]
fn zut_js_host_global_name_the_file_declares_is_typed() {
    use ::resolve_base::context::MemoryContext;
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", "let router: Router;\nhistory: Router;\nhistory.back();");
    ctx.add_node(method("back", "back", "Router::back", "router.ts", Language::Typescript, 2));
    let got = match_reference(&call("history.back", "use.ts", Language::Typescript, 3), &ctx,
        &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
    assert_eq!(got, Some(("back".into(), ResolvedBy::InstanceMethod, 0.9)));
}
