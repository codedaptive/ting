//! Lua and Luau resolution through the driver.

use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_driver::ReferenceResolver;

fn n(id: &str, kind: NodeKind, name: &str, qualified: &str, path: &str, lang: Language, line: u32, end: u32) -> Node {
    let mut result = node(id, kind, name, qualified, path, lang, line);
    result.end_line = end;
    result
}

fn file(id: &str, path: &str, lang: Language) -> Node {
    n(id, NodeKind::File, path.rsplit('/').next().unwrap(), path, path, lang, 1, 1000)
}

fn source(lines: &[(usize, &str)]) -> String {
    let mut result = vec![""; lines.iter().map(|(line, _)| *line).max().unwrap()];
    for &(line, text) in lines {
        result[line - 1] = text;
    }
    result.join("\n")
}

fn answer(
    ctx: &MemoryContext,
    from: &str,
    path: &str,
    lang: Language,
    line: u32,
    name: &str,
    kind: EdgeKind,
) -> Option<(String, ResolvedBy, f64)> {
    let text = ctx.read_file(path).unwrap();
    let text = text.lines().nth(usize::try_from(line - 1).unwrap()).unwrap();
    let end = text.rfind(name).unwrap() + name.len();
    let mut r = uref(from, name, kind.into(), path, lang, line);
    r.column = u32::try_from(text[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

mod bare_calls;
mod imports;
mod receivers;
