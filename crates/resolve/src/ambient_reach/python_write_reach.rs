use super::class_member_names::class_member_names;
use super::AmbientReach;
use crate::python::class_members::python_ref_class;
use crate::python::module_scope::{
    is_python_module_global, python_file_writes, python_own_global_writes, python_statement_text,
    PythonGlobalWrite,
};
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::module_scope::{python_member_lines, python_statement_starts};
use ::shared::{is_test_path, Language, Node, NodeKind};
use std::collections::BTreeSet;

pub(crate) fn python_write_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let mut reach = AmbientReach::default();
    let mut seen = BTreeSet::new();
    for ctx in [old, new] {
        for global in ctx.shared_nodes_in_file(path).iter() {
            if global.language != Language::Python
                || !matches!(global.kind, NodeKind::Variable | NodeKind::Constant)
                || !seen.insert(global.name.clone())
            {
                continue;
            }
            compare_writes(
                &mut reach,
                old,
                new,
                python_own_global_writes(global, old),
                python_own_global_writes(global, new),
            );
        }
    }
    compare_external(&mut reach, old, new, path);
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}

fn compare_external(
    reach: &mut AmbientReach,
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) {
    if is_test_path(path) || path == "conftest.py" || path.ends_with("/conftest.py") {
        return;
    }
    if dict_writes(old, path) != dict_writes(new, path) {
        reach.unknown.insert(Language::Python);
    }
    for global in external_globals(old, new, path) {
        let before = python_file_writes(path, &global, old);
        let after = python_file_writes(path, &global, new);
        if before.unknown != after.unknown {
            reach.unknown.insert(Language::Python);
            continue;
        }
        compare_writes(reach, old, new, Some(before.writes), Some(after.writes));
    }
}

fn compare_writes(
    reach: &mut AmbientReach,
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    before: Option<Vec<PythonGlobalWrite>>,
    after: Option<Vec<PythonGlobalWrite>>,
) {
    if before == after {
        return;
    }
    let (Some(before), Some(after)) = (before, after) else {
        reach.unknown.insert(Language::Python);
        return;
    };
    for (ctx, writes) in [(old, before), (new, after)] {
        for write in writes {
            if let Some(class) = python_ref_class(&write.r#type, &write.file, ctx) {
                reach.target_names.extend(class_member_names(ctx, &class));
            }
        }
    }
}

fn external_globals(old: &dyn ResolutionContext, new: &dyn ResolutionContext, path: &str) -> Vec<Node> {
    let Some(spelling) = cached_regex(r#"[.'"]([A-Za-z_][A-Za-z0-9_]*)"#) else {
        return Vec::new();
    };
    let mut names = BTreeSet::new();
    for ctx in [old, new] {
        if let Some(text) = ctx.read_file(path) {
            names.extend(spelling.captures_iter(&text).map(|m| m[1].to_owned()));
        }
    }
    let mut seen = BTreeSet::new();
    let mut globals = Vec::new();
    for ctx in [old, new] {
        for node in names.iter().flat_map(|name| ctx.get_nodes_by_name(name)) {
            if node.file_path != path && seen.insert(node.id.clone()) && is_python_module_global(&node, ctx) {
                globals.push(node);
            }
        }
    }
    globals
}

fn dict_writes(ctx: &dyn ResolutionContext, path: &str) -> BTreeSet<String> {
    let Some(write) = cached_regex(r"\.__dict__\s*(?:\[|\.\s*update\s*\()") else {
        return BTreeSet::new();
    };
    let lines = python_member_lines(path, ctx);
    let starts = python_statement_starts(path, ctx);
    (0..lines.len())
        .filter(|&i| starts.get(i).copied().unwrap_or(false))
        .map(|i| python_statement_text(&lines, &starts, i))
        .filter(|statement| write.is_match(statement))
        .collect()
}
