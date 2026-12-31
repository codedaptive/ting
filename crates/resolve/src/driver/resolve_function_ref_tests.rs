// codechi:test rit
//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use super::go::GoMemo;
use super::resolve_function_ref::resolve_function_ref;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn fref(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        7,
    )
}

fn at(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, kind, name, qualified, file, language, line)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    resolve_function_ref(r, &context_of(nodes), &GoMemo::default(), &JsImportResolver::new())
        .map(|m| (m.target_node_id, m.confidence))
}

fn lexical_fixture(file: &str, language: Language) -> Vec<Node> {
    let mut outer = at(
        "outer", NodeKind::Function, "outer", "outer", file, language, 10,
    );
    outer.end_line = 20;
    let mut nested = at(
        "nested", NodeKind::Function, "handler", "outer::handler", file, language, 12,
    );
    nested.end_line = 14;
    vec![outer, nested]
}

fn lexical_ref(name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        line,
    )
}

#[test]
fn lexical_reach_python_nested_outside_is_not_resolved() {
    // Fork name-matcher.ts:1601-1608 filters functions outside their lexical scope.
    assert_eq!(
        pick(
            &lexical_ref("handler", "a.py", Language::Python, 30),
            lexical_fixture("a.py", Language::Python),
        ),
        None
    );
}

#[test]
fn lexical_reach_python_nested_inside_is_resolved() {
    // Fork name-matcher.ts:1601-1608 retains functions inside their lexical scope.
    assert_eq!(
        pick(
            &lexical_ref("handler", "a.py", Language::Python, 15),
            lexical_fixture("a.py", Language::Python),
        ),
        Some(("nested".into(), 0.95))
    );
}

#[test]
fn lexical_reach_same_file_picks_reachable_namesake() {
    // Fork name-matcher.ts:1601-1608 filters before the same-file pick.
    let mut nodes = lexical_fixture("a.py", Language::Python);
    nodes.push(at(
        "top", NodeKind::Function, "handler", "handler", "a.py", Language::Python, 30,
    ));
    assert_eq!(
        pick(&lexical_ref("handler", "a.py", Language::Python, 30), nodes),
        Some(("top".into(), 0.95))
    );
}

#[test]
fn lexical_reach_cross_file_unreachable_namesake_blocks_guess() {
    // Fork name-matcher.ts:1601-1608, :1688: unreachable names still count against a cross-file guess.
    let mut nodes = lexical_fixture("a.py", Language::Python);
    nodes.push(at(
        "top", NodeKind::Function, "handler", "handler", "b.py", Language::Python, 1,
    ));
    assert_eq!(pick(&lexical_ref("handler", "c.py", Language::Python, 30), nodes), None);
}

#[test]
fn lexical_reach_outside_nested_same_file_blocks_cross_file_guess() {
    // Fork name-matcher.ts:1601-1608, :1688: the unreachable same-file name still blocks the guess.
    let mut nodes = lexical_fixture("a.py", Language::Python);
    nodes.push(at(
        "top", NodeKind::Function, "handler", "handler", "b.py", Language::Python, 1,
    ));
    assert_eq!(pick(&lexical_ref("handler", "a.py", Language::Python, 30), nodes), None);
}

#[test]
fn lexical_reach_c_nested_outside_remains_resolvable() {
    // Fork name-matcher.ts:1601-1608 applies lexical reach, which exempts C.
    assert_eq!(
        pick(
            &lexical_ref("handler", "a.c", Language::C, 30),
            lexical_fixture("a.c", Language::C),
        ),
        Some(("nested".into(), 0.95))
    );
}

#[test]
fn lexical_reach_qualified_path_does_not_filter_nested_function() {
    // Fork name-matcher.ts:1601-1608 applies reach only after the qualified path.
    assert_eq!(
        pick(
            &lexical_ref("outer::handler", "a.py", Language::Python, 30),
            lexical_fixture("a.py", Language::Python),
        ),
        Some(("nested".into(), 0.9))
    );
}

#[test]
fn the_same_file_wins_with_point_ninety_five() {
    let nodes = vec![
        at(
            "far",
            NodeKind::Function,
            "handler",
            "x.c::handler",
            "x.c",
            Language::C,
            1,
        ),
        at(
            "own",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("own".into(), 0.95))
    );
}

#[test]
fn same_file_overloads_pick_the_first_by_position() {
    let nodes = vec![
        at(
            "late",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            40,
        ),
        at(
            "early",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("early".into(), 0.9))
    );
}

#[test]
fn across_files_only_an_unambiguous_name_resolves() {
    let one = vec![at(
        "f",
        NodeKind::Function,
        "handler",
        "x.c::handler",
        "x.c",
        Language::C,
        1,
    )];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), one.clone()),
        Some(("f".into(), 0.8))
    );
    let mut two = one;
    two.push(at(
        "g",
        NodeKind::Function,
        "handler",
        "y.c::handler",
        "y.c",
        Language::C,
        1,
    ));
    assert_eq!(pick(&fref("handler", "a.c", Language::C), two), None);
}

#[test]
fn swift_scope_contract_ts_rejects_methods_and_swift_accepts_enclosing_method() {
    // Fork name-matcher.ts:1623-1650 permits Swift implicit self only in the enclosing type.
    let method = |lang| vec![at("m", NodeKind::Method, "tap", "T::tap", "a.x", lang, 1)];
    assert_eq!(
        pick(
            &fref("tap", "a.x", Language::Typescript),
            method(Language::Typescript)
        ),
        None
    );
    let mut swift_nodes = method(Language::Swift);
    swift_nodes.push(at(
        "registrar", NodeKind::Method, "wire", "T::wire", "a.x", Language::Swift, 7,
    ));
    assert_eq!(
        pick(&fref("tap", "a.x", Language::Swift), swift_nodes),
        Some(("m".into(), 0.95))
    );
}

#[test]
fn swift_scope_contract_enclosing_method_resolves() {
    // Fork name-matcher.ts:1623-1650, :1657-1676: one enclosing method resolves.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Panel::wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Method, "handleTap", "Panel::handleTap", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), Some(("tap".into(), 0.95)));
}

#[test]
fn swift_scope_contract_other_type_method_is_refused() {
    // Fork name-matcher.ts:1623-1650: another type has no implicit self.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Panel::wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Method, "handleTap", "Other::handleTap", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), None);
}

#[test]
fn swift_scope_contract_extension_method_shorter_prefix_resolves() {
    // Fork name-matcher.ts:1640-1646: an extension prefix can be a suffix of the enclosing type.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Module::Holder::wire", "a.swift", Language::Swift, 7),
        at("method", NodeKind::Method, "m", "Holder::m", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("m", "a.swift", Language::Swift), nodes), Some(("method".into(), 0.95)));
}

#[test]
fn swift_scope_contract_extension_method_longer_prefix_resolves() {
    // Fork name-matcher.ts:1640-1646: the enclosing prefix can be a suffix of the method's type.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Holder::wire", "a.swift", Language::Swift, 7),
        at("method", NodeKind::Method, "m", "Module::Holder::m", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("m", "a.swift", Language::Swift), nodes), Some(("method".into(), 0.95)));
}

#[test]
fn swift_scope_contract_top_level_cannot_reference_method() {
    // Fork name-matcher.ts:1623-1650: top-level code has no implicit self.
    let nodes = vec![
        at("registrar", NodeKind::Function, "wire", "wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Method, "handleTap", "Panel::handleTap", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), None);
}

#[test]
fn swift_scope_contract_unknown_from_cannot_reference_method() {
    // Fork name-matcher.ts:1630-1638: a missing from node supplies no implicit-self prefix.
    let nodes = vec![at("tap", NodeKind::Method, "handleTap", "Panel::handleTap", "a.swift", Language::Swift, 12)];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), None);
}

#[test]
fn swift_scope_contract_free_function_remains_available() {
    // Fork name-matcher.ts:1623-1636: implicit-self filtering leaves free functions alone.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Other::wire", "a.swift", Language::Swift, 7),
        at("tap", NodeKind::Function, "handleTap", "handleTap", "a.swift", Language::Swift, 12),
        at("other_method", NodeKind::Method, "handleTap", "Panel::handleTap", "a.swift", Language::Swift, 3),
    ];
    assert_eq!(pick(&fref("handleTap", "a.swift", Language::Swift), nodes), Some(("tap".into(), 0.95)));
}

#[test]
fn swift_scope_contract_enclosing_method_overloads_are_refused() {
    // Fork name-matcher.ts:1657-1667: a same-file all-method overload family is ambiguous.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Session::wire", "a.swift", Language::Swift, 7),
        at("first", NodeKind::Method, "request", "Session::request", "a.swift", Language::Swift, 12),
        at("second", NodeKind::Method, "request", "Session::request", "a.swift", Language::Swift, 20),
    ];
    assert_eq!(pick(&fref("request", "a.swift", Language::Swift), nodes), None);
}

#[test]
fn swift_scope_contract_mixed_function_and_method_are_not_all_methods() {
    // Fork name-matcher.ts:1657-1675: only an all-method family is refused.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Session::wire", "a.swift", Language::Swift, 7),
        at("method", NodeKind::Method, "request", "Session::request", "a.swift", Language::Swift, 20),
        at("function", NodeKind::Function, "request", "request", "a.swift", Language::Swift, 12),
    ];
    assert_eq!(pick(&fref("request", "a.swift", Language::Swift), nodes), Some(("function".into(), 0.9)));
}

#[test]
fn swift_scope_contract_rust_other_type_method_still_resolves() {
    // Fork name-matcher.ts:1630-1650: implicit-self filtering applies only to Swift.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Panel::wire", "a.rs", Language::Rust, 7),
        at("tap", NodeKind::Method, "handleTap", "Other::handleTap", "a.rs", Language::Rust, 12),
    ];
    assert_eq!(pick(&fref("handleTap", "a.rs", Language::Rust), nodes), Some(("tap".into(), 0.95)));
}

#[test]
fn swift_scope_contract_rust_method_overloads_still_pick_first_by_position() {
    // Fork name-matcher.ts:1657-1675: the all-method refusal applies only to Swift.
    let nodes = vec![
        at("registrar", NodeKind::Method, "wire", "Session::wire", "a.rs", Language::Rust, 7),
        at("late", NodeKind::Method, "request", "Session::request", "a.rs", Language::Rust, 20),
        at("early", NodeKind::Method, "request", "Session::request", "a.rs", Language::Rust, 12),
    ];
    assert_eq!(pick(&fref("request", "a.rs", Language::Rust), nodes), Some(("early".into(), 0.9)));
}

#[test]
fn python_accepts_a_class_as_a_value() {
    let class = vec![at(
        "c",
        NodeKind::Class,
        "Model",
        "m.py::Model",
        "m.py",
        Language::Python,
        1,
    )];
    assert_eq!(
        pick(&fref("Model", "a.py", Language::Python), class),
        Some(("c".into(), 0.8))
    );
}

#[test]
fn the_registering_node_is_not_its_own_target() {
    let own = at(
        "registrar",
        NodeKind::Function,
        "handler",
        "a.c::handler",
        "a.c",
        Language::C,
        1,
    );
    assert_eq!(pick(&fref("handler", "a.c", Language::C), vec![own]), None);
}

#[test]
fn zut_python_self_function_ref_resolves_enclosing_method() {
    // Fork name-matcher.ts:296-307, :349-354, :1529-1531.
    let mut class = at("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
    class.end_line = 8;
    let mut caller = at("registrar", NodeKind::Method, "execute", "C::execute", "a.py", Language::Python, 2);
    caller.end_line = 4;
    let mut method = at("view", NodeKind::Method, "_view", "C::_view", "a.py", Language::Python, 5);
    method.end_line = 6;
    let mut ctx = context_of(vec![class, caller, method]);
    ctx.add_file("a.py", "class C:\n    def execute(self):\n        return self._view\n\n    def _view(self):\n        pass\n");
    let r = lexical_ref("self._view", "a.py", Language::Python, 3);
    let result = resolve_function_ref(&r, &ctx, &GoMemo::default(), &JsImportResolver::new());
    assert_eq!(result.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by)),
        Some(("view", 0.9, ResolvedBy::FunctionRef)));
}

#[test]
fn zut_non_self_python_dotted_reference_stays_unresolved() {
    // Only a `self`/`cls` receiver resolves (fork name-matcher.ts:353-355); other receivers are not ported.
    let mut class = at("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
    class.end_line = 20;
    let mut method = at("m", NodeKind::Method, "run", "C::run", "a.py", Language::Python, 10);
    method.end_line = 11;
    assert_eq!(pick(&fref("obj.run", "a.py", Language::Python), vec![class, method]), None);
}

#[test]
fn zut_this_and_go_dotted_references_stay_unresolved() {
    // Fork name-matcher.ts:1529-1531 sends Go dotted names to matchMemberFunctionRef; :310 is its import branch, :330
    // its typed-receiver branch. This fixture has no import, no file to type `obj` from and no type named `obj`.
    let ts_method = at("m", NodeKind::Method, "run", "C::run", "a.ts", Language::Typescript, 1);
    let go_method = at("m", NodeKind::Method, "run", "C::run", "a.go", Language::Go, 1);
    assert_eq!(pick(&fref("this.run", "a.ts", Language::Typescript), vec![ts_method]), None);
    assert_eq!(pick(&fref("obj.run", "a.go", Language::Go), vec![go_method]), None);
}

// Fork name-matcher.ts:1529-1531: a Go dotted name goes to the fork's member matcher, never to a bare-name match.
#[test]
fn zut_fo6c_goguard_dotted_function_name_is_not_a_bare_name_match() {
    let function = at("f", NodeKind::Function, "obj.run", "obj.run", "a.go", Language::Go, 1);
    assert_eq!(pick(&fref("obj.run", "a.go", Language::Go), vec![function]), None);
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:296-329 with import-resolver.ts:4211-4241.
#[test]
fn zut_go_package_member_function_ref_resolves_through_the_import() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("main.go", "package main\nimport \"example.com/project/store\"\nfunc main() {\n    use(store.Open)\n}\n");
    let member = |id: &str, kind: NodeKind, name: &str, file: &str, exported: bool| {
        let mut n = at(id, kind, name, &format!("{file}::{name}"), file, Language::Go, 1);
        n.is_exported = Some(exported);
        n
    };
    for n in [
        member("open", NodeKind::Function, "Open", "store/open.go", true),
        member("missing", NodeKind::Function, "Missing", "other/missing.go", true),
        member("manager", NodeKind::Struct, "Manager", "store/manager.go", true),
    ] {
        ctx.add_node(n);
    }
    // The `store.Open` row is the control: it shows the fixture's import maps to `store/`, so the rows after it fail
    // if the head check, the package-directory check or the function-kind check is lost.
    let rows: [(&str, &str, Option<(&str, f64, ResolvedBy)>); 4] = [
        ("control: exported function in the import's package", "store.Open", Some(("open", 0.9, ResolvedBy::FunctionRef))),
        ("head that is no import: the lone `Open` by unique name", "rs.Open", Some(("open", 0.8, ResolvedBy::FunctionRef))),
        ("member only in another package", "store.Missing", None),
        ("member that is a struct", "store.Manager", None),
    ];
    let memo = GoMemo::default();
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, name, want)| {
            let r = lexical_ref(name, "main.go", Language::Go, 4);
            let got = resolve_function_ref(&r, &ctx, &memo, &JsImportResolver::new());
            let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by));
            (got != *want).then(|| format!("{label}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_member_pointer_resolves_on_its_scope() {
    let nodes = vec![
        at(
            "w",
            NodeKind::Method,
            "on_click",
            "ui.cc::Widget::on_click",
            "ui.cc",
            Language::Cpp,
            3,
        ),
        at(
            "o",
            NodeKind::Method,
            "on_click",
            "ui.cc::Other::on_click",
            "ui.cc",
            Language::Cpp,
            9,
        ),
    ];
    assert_eq!(
        pick(
            &fref("Widget::on_click", "a.cc", Language::Cpp),
            nodes.clone()
        ),
        Some(("w".into(), 0.9))
    );
    assert_eq!(
        pick(&fref("Nope::on_click", "a.cc", Language::Cpp), nodes),
        None
    );
}

#[test]
fn zut_an_out_of_repo_import_leaves_the_same_file_function_value_answer() {
    // Fork name-matcher.ts:1662-1698: the out-of-repo guard refuses only the lone cross-file answer; a same-file
    // function still answers (0.95). The declared and undeclared package rows are the integration test's
    // (js_over_links::zit_function_value_from_package_is_not_a_project_function).
    let rows: [(&str, &str, Option<(&str, f64)>); 1] = [
        ("import { noop } from 'lodash';\nfunction noop() {}\nrun(p => p.then(noop));\n", "src/use.js", Some(("local", 0.95))),
    ];
    for (source, file, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", r#"{"dependencies":{"lodash":"*"}}"#);
        ctx.add_file(file, source);
        ctx.add_file("src/stub.js", "export function noop() {}\n");
        ctx.add_node(at("stub", NodeKind::Function, "noop", "noop", "src/stub.js", Language::Javascript, 1));
        if source.contains("function noop") {
            ctx.add_node(at("local", NodeKind::Function, "noop", "noop", file, Language::Javascript, 2));
        }
        let r = lexical_ref("noop", file, Language::Javascript, 2);
        let found = resolve_function_ref(&r, &ctx, &GoMemo::default(), &JsImportResolver::new());
        assert_eq!(found.map(|m| (m.target_node_id, m.confidence)), expected.map(|(id, c)| (id.to_string(), c)), "{source}");
    }
}
