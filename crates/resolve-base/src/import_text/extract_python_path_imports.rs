use std::collections::HashMap;

use crate::python::module_scope::{
    python_assignment, python_code_bytes, python_import_bindings, PythonAssignmentParts,
};
use crate::python::text::{python_bracket_depth, python_target_binds, PYTHON_IDENTIFIER};
use crate::types::ImportMapping;

struct Load {
    name: String,
    path: String,
    start: usize,
    end: usize,
}

pub(super) fn extract_python_path_imports(code: &str) -> Vec<ImportMapping> {
    if !code.contains("spec_from_file_location") || !code.contains("module_from_spec") {
        return Vec::new();
    }
    let mut specs = HashMap::new();
    let mut loads = Vec::new();
    let mut line = 1;
    for statement in split_outer(code, b'\n').unwrap_or_default() {
        if !statement.starts_with(char::is_whitespace) && !statement.is_empty() {
            record_binding(statement, line, &mut specs, &mut loads);
        }
        line += statement.bytes().filter(|&c| c == b'\n').count() + 1;
    }
    loads
        .into_iter()
        .map(|load| ImportMapping {
            local_name: load.name,
            exported_name: "*".into(),
            source: format!("file:{}:{}:{}", load.start, load.end, load.path),
            is_namespace: true,
            is_default: false,
            resolved_path: None,
        })
        .collect()
}

fn record_binding(
    statement: &str,
    start: usize,
    specs: &mut HashMap<String, String>,
    loads: &mut Vec<Load>,
) {
    let assignment = python_assignment(statement);
    let rebound = |name: &str| rebinds(statement, assignment.as_ref(), name);
    for load in &mut *loads {
        if load.end == usize::MAX && rebound(&load.name) {
            load.end = start;
        }
    }
    let binding = assignment.as_ref().and_then(|a| {
        let [target] = a.targets.as_slice() else { return None };
        let name = target.trim();
        (!a.augmented && PYTHON_IDENTIFIER.as_ref()?.is_match(name))
            .then_some((name, a.value.trim()))
    });
    let load = binding.and_then(|(name, value)| {
        let args = arguments(value, "importlib.util.module_from_spec")?;
        let [spec] = args.as_slice() else { return None };
        Some(Load {
            name: name.into(),
            path: specs.get(spec.trim())?.clone(),
            start,
            end: usize::MAX,
        })
    });
    loads.extend(load);
    specs.retain(|name, _| !rebound(name));
    if let Some((name, path)) = binding.and_then(|(name, value)| Some((name, spec_path(value)?))) {
        specs.insert(name.to_owned(), path);
    }
}

fn rebinds(statement: &str, assignment: Option<&PythonAssignmentParts>, name: &str) -> bool {
    if let Some(a) = assignment {
        return a.targets.iter().any(|t| python_target_binds(t, name));
    }
    if let Some(target) = statement.strip_prefix("del ") {
        return python_target_binds(target, name);
    }
    let mut words = statement.split_whitespace();
    if matches!(words.next(), Some("def" | "class")) {
        return words.next().and_then(|w| w.split(['(', ':']).next()) == Some(name);
    }
    python_import_bindings(statement, name).is_some_and(|b| !b.is_empty())
}

fn split_outer(text: &str, delimiter: u8) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    let (mut from, mut depth) = (0, 0);
    for (i, c) in python_code_bytes(text) {
        if depth == 0 && matches!(c, b')' | b']' | b'}') {
            return None;
        }
        depth = python_bracket_depth(char::from(c), depth);
        if depth == 0 && c == delimiter {
            parts.push(&text[from..i]);
            from = i + 1;
        }
    }
    parts.push(&text[from..]);
    (depth == 0).then_some(parts)
}

fn arguments<'a>(value: &'a str, callee: &str) -> Option<Vec<&'a str>> {
    let inner = value
        .strip_prefix(callee)?
        .trim_start()
        .strip_prefix('(')?
        .strip_suffix(')')?
        .trim();
    split_outer(inner.strip_suffix(',').unwrap_or(inner), b',')
}

fn spec_path(value: &str) -> Option<String> {
    let args = arguments(value, "importlib.util.spec_from_file_location")?;
    let second = args.get(1)?.trim();
    let location = args
        .iter()
        .find_map(|arg| {
            let (key, value) = arg.split_once('=')?;
            (key.trim() == "location").then_some(value.trim())
        })
        .or_else(|| python_assignment(second).is_none().then_some(second))?;
    location_path(location)
}

fn location_path(location: &str) -> Option<String> {
    if let Some(args) = arguments(location, "Path(__file__).with_name") {
        let [arg] = args.as_slice() else { return None };
        let name = literal(arg)?;
        return (name.ends_with(".py") && !name.contains('/')).then(|| format!("./{name}"));
    }
    let parts = split_outer(location, b'/')?;
    if parts.iter().any(|p| p.trim().is_empty()) {
        return None;
    }
    let mut pieces: Vec<_> = parts.iter().rev().map_while(|piece| literal(piece)).collect();
    pieces.reverse();
    let path = pieces.join("/");
    (path.ends_with(".py") && !path.split('/').any(|part| matches!(part, "" | "." | "..")))
        .then_some(path)
}

fn literal(piece: &str) -> Option<&str> {
    let text = piece.trim();
    let quote = text.chars().next().filter(|&c| matches!(c, '\'' | '"'))?;
    let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
    (!inner.contains([quote, '\\'])).then_some(inner)
}
