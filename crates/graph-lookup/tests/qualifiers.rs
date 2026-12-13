#[path = "../../graph/tests/support/rows.rs"]
mod support;

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use graph_lookup::matches_symbol;
use support::node;

fn fake(kind: NodeKind, name: &str, qn: &str, path: &str, language: Language) -> Node {
    node("n1", kind, name, qn, path, language, 1)
}

fn m(n: &Node, symbol: &str) -> bool {
    matches_symbol(n, symbol, None)
}

#[test]
fn a_root_package_is_named_by_the_package_clause_of_go_files_only() {
    let go = Language::Go;
    let next = fake(NodeKind::Method, "Next", "Context::Next", "context.go", go);
    let default = fake(NodeKind::Function, "Default", "Default", "utils.go", go);
    let gin = |p: &str| (p == "context.go" || p == "utils.go").then(|| "gin".to_string());
    assert!(matches_symbol(&next, "gin.Context.Next", Some(&gin)));
    assert!(matches_symbol(&default, "gin.Default", Some(&gin)));
    assert!(!m(&next, "gin.Context.Next"));
    assert!(!matches_symbol(&next, "echo.Context.Next", Some(&gin)));
    let ts = fake(NodeKind::Method, "Next", "Context::Next", "context.ts", Language::Typescript);
    let always = |_: &str| Some("gin".to_string());
    assert!(!matches_symbol(&ts, "gin.Context.Next", Some(&always)));
}

#[test]
fn a_python_package_module_class_method() {
    let save = fake(NodeKind::Method, "save", "Model::save", "app/models.py", Language::Python);
    assert!(m(&save, "app.models.Model.save"));
    assert!(!m(&save, "other.models.Model.save"));
}

#[test]
fn a_type_member_needs_its_own_type_in_a_path_qualifier() {
    let cs = Language::Csharp;
    let price = fake(NodeKind::Method, "Price", "LegacyFormat::Price", "src/Format.cs", cs);
    assert!(!m(&price, "Format.Price"));
    assert!(m(&price, "LegacyFormat.Price"));
}

#[test]
fn an_erlang_arity_must_match_when_the_node_has_one() {
    let erl = Language::Erlang;
    let start = fake(NodeKind::Function, "start", "app:start/0", "src/app.erl", erl);
    assert!(m(&start, "start/0"));
    assert!(!m(&start, "start/1"));
    let plain = fake(NodeKind::Function, "start", "start", "src/app.erl", erl);
    assert!(!m(&plain, "start/0"));
}
