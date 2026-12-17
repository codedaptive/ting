// codechi:test zit
//! `lookup_symbol_nodes`: symbol-lookup.test.ts's module-qualified lookups (#173), `Session.request`, and
//! "lookupSymbolNodes — the shared path", over fake hosts holding what those fixtures index to.

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind as K;
use crate::graph::symbol_lookup::lookup_symbol_nodes;
use crate::graph::symbol_lookup::SymbolLookupResult;
use crate::graph::test_support::node;
use crate::graph::test_support::FakeLookupHost;

fn rust_workspace() -> FakeLookupHost {
    let rs = Language::Rust;
    let f = |path: &str| {
        node(
            &format!("file:{path}"),
            K::File,
            path.rsplit('/').next().unwrap(),
            path,
            path,
            rs,
            1,
        )
    };
    let func =
        |id: &str, name: &str, path: &str, line| node(id, K::Function, name, name, path, rs, line);
    FakeLookupHost::new(vec![
        f("src/lib.rs"),
        f("src/configurator/mod.rs"),
        f("src/configurator/stage_apply.rs"),
        f("src/configurator/stage_detect.rs"),
        f("src/scheduler.rs"),
        func("apply_run", "run", "src/configurator/stage_apply.rs", 1),
        func(
            "render",
            "render_and_write",
            "src/configurator/stage_apply.rs",
            6,
        ),
        func("detect_run", "run", "src/configurator/stage_detect.rs", 1),
        func("due", "run_due_tasks", "src/scheduler.rs", 1),
    ])
}

fn ids(r: &SymbolLookupResult) -> Vec<&str> {
    r.nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn module_qualified_rust_names_pick_their_module() {
    let host = rust_workspace();
    for q in [
        "stage_apply::run",
        "configurator::stage_apply::run",
        "crate::configurator::stage_apply::run",
        "configurator/stage_apply/run",
    ] {
        let r = lookup_symbol_nodes(&host, q, None);
        assert_eq!(ids(&r), ["apply_run"], "{q}");
        assert!(!r.ambiguous);
    }
}

#[test]
fn a_bare_name_is_every_exact_definition_and_ambiguous() {
    let r = lookup_symbol_nodes(&rust_workspace(), "run", None);
    assert_eq!(ids(&r), ["apply_run", "detect_run"]);
    assert!(r.ambiguous);
}

#[test]
fn unknown_or_fuzzy_names_resolve_to_nothing() {
    let host = rust_workspace();
    for q in ["stage_apply::nonexistent_fn", "run_due", "missing::run"] {
        assert_eq!(
            lookup_symbol_nodes(&host, q, None),
            SymbolLookupResult {
                nodes: vec![],
                ambiguous: false
            },
            "{q}"
        );
    }
}

#[test]
fn a_file_basename_is_found_through_the_search() {
    let r = lookup_symbol_nodes(&rust_workspace(), "stage_apply", None);
    assert_eq!(ids(&r), ["file:src/configurator/stage_apply.rs"]);
}

#[test]
fn a_qualified_method_beats_the_bare_function() {
    let ts = Language::Typescript;
    let host = FakeLookupHost::new(vec![
        node(
            "cls",
            K::Class,
            "Session",
            "Session",
            "src/session.ts",
            ts,
            1,
        ),
        node(
            "m",
            K::Method,
            "request",
            "Session::request",
            "src/session.ts",
            ts,
            2,
        ),
        node(
            "fn",
            K::Function,
            "request",
            "request",
            "src/session.ts",
            ts,
            4,
        ),
    ]);
    let r = lookup_symbol_nodes(&host, "Session.request", None);
    assert_eq!(ids(&r), ["m"]);
}

fn polyglot() -> FakeLookupHost {
    let (ts, py) = (Language::Typescript, Language::Python);
    FakeLookupHost::new(vec![
        node(
            "ts:group",
            K::Function,
            "group",
            "group",
            "client/chart.ts",
            ts,
            1,
        ),
        node(
            "ts:import",
            K::Import,
            "group",
            "group",
            "client/Editor.tsx",
            Language::Tsx,
            1,
        ),
        node(
            "ts:editor",
            K::Function,
            "Editor",
            "Editor",
            "client/Editor.tsx",
            Language::Tsx,
            2,
        ),
        node(
            "py:group",
            K::Function,
            "group",
            "group",
            "pkg/fmtutil/format.py",
            py,
            1,
        ),
        node(
            "py:import",
            K::Import,
            "group",
            "group",
            "pkg/planner.py",
            py,
            1,
        ),
    ])
}

#[test]
fn a_polyglot_bare_name_spans_both_languages() {
    let r = lookup_symbol_nodes(&polyglot(), "group", None);
    let defs: Vec<&Node> = r.nodes.iter().filter(|n| n.kind == K::Function).collect();
    assert_eq!(defs.len(), 2);
    assert!(
        defs.iter().any(|n| n.language == Language::Typescript)
            && defs.iter().any(|n| n.language == Language::Python)
    );
    assert!(r.ambiguous);
}

#[test]
fn a_qualified_name_selects_one_language_without_the_search() {
    let mut host = polyglot();
    host.search_override = vec![("fmtutil.format.group".into(), vec![])];
    let chart = lookup_symbol_nodes(&host, "chart.group", None);
    assert_eq!(ids(&chart), ["ts:group"]);
    assert!(!chart.ambiguous);
    assert_eq!(
        ids(&lookup_symbol_nodes(&host, "fmtutil.format.group", None)),
        ["py:group"]
    );
}

#[test]
fn polyglot_misses_resolve_to_nothing() {
    let host = polyglot();
    for q in ["chart.nonexistent_fn", "grou", "Group", "missing.group"] {
        assert_eq!(
            lookup_symbol_nodes(&host, q, None),
            SymbolLookupResult {
                nodes: vec![],
                ambiguous: false
            },
            "{q}"
        );
    }
}

#[test]
fn keepers_come_before_generated_stubs_in_a_stable_order() {
    let go = Language::Go;
    let host = FakeLookupHost::new(vec![
        node("a", K::Function, "Get", "Get", "api/a.pb.go", go, 1),
        node("b", K::Function, "Get", "Get", "api/b.go", go, 1),
        node("c", K::Function, "Get", "Get", "api/c.pb.go", go, 1),
        node("d", K::Function, "Get", "Get", "api/d.go", go, 1),
    ]);
    assert_eq!(
        ids(&lookup_symbol_nodes(&host, "Get", None)),
        ["b", "d", "a", "c"]
    );
}
