//! `is_entry`: the entry-point rule (fork orphans.ts `isEntry`, `isMainType`, `isTopLevel`, `isModuleLevel`).

use tool_orphans_graph::cached_nodes;
use tool_orphans_graph::conforming_types;
use super::has_mark::has_mark;
use super::has_mark::MarkSite;
use tool_orphans_graph::MEMBER_KINDS;
use tool_orphans_graph::RunState;
use tool_orphans_graph::TYPE_KINDS;
use tool_orphans_model::OrphanNode;
use regex::Regex;
use std::sync::LazyLock;
use graph_data::GraphError;

/// Python data-model methods, called by the interpreter rather than by indexed callers.
static PYTHON_DUNDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^__[A-Za-z0-9_]+__$").unwrap_or_else(|err| panic!("invalid dunder pattern: {err}")));
/// Module-level Python runtime hooks (PEP 562).
const PYTHON_MODULE_HOOKS: [&str; 2] = ["__getattr__", "__dir__"];

/// Whether the runtime calls `s` though nothing in the index does: a Swift type declared under `@main`; a top-level
/// Go `function` named `init`; a Python `method` with a dunder name; a module-level Python `function` named
/// `__getattr__` or `__dir__`; a top-level `function` named `main`; a method or function named `main` held by an
/// `@main` type. Top-level: no function or method holds it; module-level: no function, method or type holds it.
pub(super) fn is_entry(st: &mut RunState<'_>, s: &OrphanNode) -> Result<bool, GraphError> {
    if TYPE_KINDS.contains(&s.kind.as_str()) {
        return Ok(is_main_type(st, s));
    }
    if s.language == "go" && s.kind == "function" && s.name == "init" {
        return held_by_none(st, s, &MEMBER_KINDS);
    }
    if s.language == "python" && PYTHON_DUNDER.is_match(&s.name) {
        if s.kind == "method" {
            return Ok(true);
        }
        if s.kind == "function" {
            let module_level = [MEMBER_KINDS.as_slice(), TYPE_KINDS.as_slice()].concat();
            return Ok(PYTHON_MODULE_HOOKS.contains(&s.name.as_str()) && held_by_none(st, s, &module_level)?);
        }
    }
    if s.name != "main" {
        return Ok(false);
    }
    if s.kind == "function" && held_by_none(st, s, &MEMBER_KINDS)? {
        return Ok(true);
    }
    if !MEMBER_KINDS.contains(&s.kind.as_str()) {
        return Ok(false);
    }
    Ok(conforming_types(st, s).iter().any(|t| is_main_type(st, t)))
}

/// Whether none of `s`'s `contains` parents has one of `kinds`.
fn held_by_none(st: &mut RunState<'_>, s: &OrphanNode, kinds: &[&str]) -> Result<bool, GraphError> {
    let parents = st.parents.get(&s.id).cloned().unwrap_or_default();
    Ok(!cached_nodes(st, &parents)?.iter().any(|p| kinds.contains(&p.kind.as_str())))
}

/// Whether the type `t` is declared under `@main`, cached by id.
fn is_main_type(st: &mut RunState<'_>, t: &OrphanNode) -> bool {
    if let Some(&main) = st.main_types.get(&t.id) {
        return main;
    }
    let site = MarkSite { name: &t.name, path: &t.path, start_line: t.start_line, start_column: Some(t.start_column) };
    let main = has_mark(st, &site, &t.language, true);
    st.main_types.insert(t.id.clone(), main);
    main
}
