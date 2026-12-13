use super::python_spec_location_files;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::text::PYTHON_IDENTIFIER;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Node, NodeKind};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

const SPEC: &str = "spec_from_file_location";

pub(crate) fn python_path_loaded_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<ResolvedRef>> {
    let content = ctx.read_file(&r.file_path)?;
    if !content.contains("module_from_spec") || !PYTHON_IDENTIFIER.as_ref()?.is_match(receiver) {
        return None;
    }
    let source = strip_comments_for_regex(&content, CommentLang::Python);
    let location = loaded_location(&source, receiver, usize::try_from(r.line).ok()?)?;
    let files = python_spec_location_files(location, &r.file_path, ctx);
    let [file] = files.as_slice() else { return Some(None) };
    let nodes = ctx.shared_nodes_in_file(file);
    let mut targets = nodes.iter().filter(|n| n.name == method && module_target(n, &nodes));
    Some(match (targets.next(), targets.next()) {
        (Some(target), None) => Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import)),
        _ => None,
    })
}

fn module_target(node: &Node, nodes: &[Node]) -> bool {
    matches!(node.kind, NodeKind::Function | NodeKind::Class)
        && !nodes.iter().any(|owner| {
            owner.id != node.id
                && matches!(owner.kind, NodeKind::Class | NodeKind::Function | NodeKind::Method)
                && owner.start_line <= node.start_line
                && node.start_line <= owner.end_line
        })
}

fn loaded_location<'a>(source: &'a str, receiver: &str, line: usize) -> Option<&'a str> {
    let (at, module) = assignment(source, line, receiver, "module_from_spec")?;
    let arg = *arguments(module)?.first()?;
    let spec = if PYTHON_IDENTIFIER.as_ref()?.is_match(arg) {
        assignment(source, at, arg, SPEC)?.1
    } else {
        call_start(arg, SPEC)?
    };
    let args = arguments(spec)?;
    for arg in &args {
        if let Some(value) = arg.strip_prefix("location").and_then(|s| s.trim_start().strip_prefix('=')) {
            return Some(value.trim());
        }
    }
    Some(args.get(1).copied().unwrap_or_default())
}

fn assignment<'a>(source: &'a str, line: usize, name: &str, function: &str) -> Option<(usize, &'a str)> {
    let starts = std::iter::once(0).chain(source.match_indices('\n').map(|(i, _)| i + 1));
    starts.take(line).enumerate().filter_map(|(i, start)| {
        let rhs = source[start..].trim_start_matches([' ', '\t']).strip_prefix(name)?
            .trim_start_matches([' ', '\t']).strip_prefix('=')?;
        Some((i + 1, call_start(rhs, function)?))
    }).last()
}

fn call_start<'a>(text: &'a str, function: &str) -> Option<&'a str> {
    let text = text.trim_start_matches([' ', '\t']);
    let open = text.find(['(', '\n'])?;
    let name = text[..open].trim_end().rsplit('.').next()?;
    if name != function {
        return None;
    }
    text[open..].strip_prefix('(')
}

fn arguments(text: &str) -> Option<Vec<&str>> {
    let mut args = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\'' | '"' => skip_string(&mut chars, c)?,
            '(' | '[' | '{' => depth += 1,
            ',' | ')' if depth == 0 => {
                args.push(text[start..i].trim());
                if c == ')' {
                    return Some(args);
                }
                start = i + 1;
            }
            ')' | ']' | '}' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

fn skip_string(chars: &mut std::str::CharIndices<'_>, quote: char) -> Option<()> {
    while let Some((_, c)) = chars.next() {
        if c == quote {
            return Some(());
        }
        if c == '\\' {
            chars.next()?;
        }
    }
    None
}
