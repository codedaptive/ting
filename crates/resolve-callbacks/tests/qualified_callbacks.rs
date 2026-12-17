//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{Language, Node, NodeKind, ReferenceKind};
use resolve_callbacks::resolve_function_ref;
use resolve_go_memo::GoMemo;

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
fn python_self_function_ref_resolves_enclosing_method() {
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
fn non_self_python_dotted_reference_stays_unresolved() {
    // Only a `self`/`cls` receiver resolves (fork name-matcher.ts:353-355); other receivers are not ported.
    let mut class = at("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
    class.end_line = 20;
    let mut method = at("m", NodeKind::Method, "run", "C::run", "a.py", Language::Python, 10);
    method.end_line = 11;
    assert_eq!(pick(&fref("obj.run", "a.py", Language::Python), vec![class, method]), None);
}

#[test]
fn go_package_member_function_ref_resolves_through_the_import() {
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
