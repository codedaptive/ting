// codechi:test rit
//! `matches_symbol`: symbol-lookup.test.ts "containers whose own name contains a separator" and
//! symbol-lookup-go-packages.test.ts "a package, then the scope inside it", plus the arity and basename rules.

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::graph::symbol_lookup::matches_symbol;
use crate::graph::test_support::node;

fn fake(kind: NodeKind, name: &str, qn: &str, path: &str, language: Language) -> Node {
    node("n1", kind, name, qn, path, language, 1)
}

fn m(n: &Node, symbol: &str) -> bool {
    matches_symbol(n, symbol, None)
}

#[test]
fn dotted_module_containers() {
    let n = fake(
        NodeKind::Function,
        "group",
        "AppWeb.Format::group",
        "lib/format.ex",
        Language::Typescript,
    );
    assert!(m(&n, "AppWeb.Format.group"));
    assert!(m(&n, "AppWeb.Format::group"));
    assert!(m(&n, "Format.group"));
    assert!(!m(&n, "ebFormat.group"));
    assert!(!m(&n, "Other.Format.group"));
    assert!(!m(&n, "AppWeb.Format.other"));
}

#[test]
fn a_package_then_the_scope_inside_it() {
    let go = Language::Go;
    let refresh = fake(
        NodeKind::Method,
        "refresh",
        "Discovery::refresh",
        "discovery/refresh/refresh.go",
        go,
    );
    let uyuni = fake(
        NodeKind::Method,
        "refresh",
        "Discovery::refresh",
        "discovery/uyuni/uyuni.go",
        go,
    );
    assert!(m(&refresh, "refresh.Discovery.refresh"));
    assert!(m(&uyuni, "uyuni.Discovery.refresh"));
    assert!(m(&refresh, "discovery.refresh.Discovery.refresh"));
    assert!(!m(&uyuni, "refresh.Discovery.refresh"));
    assert!(!m(&refresh, "uyuni.Discovery.refresh"));
    assert!(!m(&refresh, "nope.Discovery.refresh"));
    assert!(!m(&refresh, "refresh.Other.refresh"));
    assert!(!m(&refresh, "Discovery.refresh.refresh"));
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
    let ts = fake(
        NodeKind::Method,
        "Next",
        "Context::Next",
        "context.ts",
        Language::Typescript,
    );
    let always = |_: &str| Some("gin".to_string());
    assert!(!matches_symbol(&ts, "gin.Context.Next", Some(&always)));
}

#[test]
fn a_python_package_module_class_method() {
    let save = fake(
        NodeKind::Method,
        "save",
        "Model::save",
        "app/models.py",
        Language::Python,
    );
    assert!(m(&save, "app.models.Model.save"));
    assert!(!m(&save, "other.models.Model.save"));
}

#[test]
fn rust_paths_and_file_basenames() {
    let rs = Language::Rust;
    let run = fake(
        NodeKind::Function,
        "run",
        "run",
        "src/configurator/stage_apply.rs",
        rs,
    );
    assert!(m(&run, "stage_apply::run"));
    assert!(m(&run, "crate::configurator::stage_apply::run"));
    assert!(m(&run, "configurator/stage_apply/run"));
    assert!(!m(&run, "stage_detect::run"));
    assert!(!m(&run, "crate::run"));
    let file = fake(
        NodeKind::File,
        "stage_apply.rs",
        "stage_apply.rs",
        "src/configurator/stage_apply.rs",
        rs,
    );
    assert!(m(&file, "stage_apply"));
}

#[test]
fn a_type_member_needs_its_own_type_in_a_path_qualifier() {
    let cs = Language::Csharp;
    let price = fake(
        NodeKind::Method,
        "Price",
        "LegacyFormat::Price",
        "src/Format.cs",
        cs,
    );
    assert!(!m(&price, "Format.Price"));
    assert!(m(&price, "LegacyFormat.Price"));
}

#[test]
fn an_erlang_arity_must_match_when_the_node_has_one() {
    let erl = Language::Erlang;
    let start = fake(
        NodeKind::Function,
        "start",
        "app:start/0",
        "src/app.erl",
        erl,
    );
    assert!(m(&start, "start/0"));
    assert!(!m(&start, "start/1"));
    let plain = fake(NodeKind::Function, "start", "start", "src/app.erl", erl);
    assert!(!m(&plain, "start/0"));
}
