//! `scala_local_binder`: the definition around a Scala site that binds the name itself.

use std::sync::Arc;

use regex::Regex;

use crate::scala_type_kinds::SCALA_TYPE_KINDS;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Fork `SCALA_FUNCTION_KINDS` (`name-matcher.ts:7826`).
const SCALA_FUNCTION_KINDS: [NodeKind; 2] = [NodeKind::Method, NodeKind::Function];

/// The fork's binder pattern (`name-matcher.ts:7804`): a parameter `(name:` (`implicit` / `using` too), a
/// `val` / `var` / `def` / `lazy val`, a lambda or `for` parameter `name =>` / `name <-`, or `(name, …) =>`. The
/// `regex` crate has no lookbehind, so the third form's `(?<![\w$.])` consumes the character before the name; that
/// character sits in the same block as the name, so the block test below reads the same.
fn binder_pattern(name: &str) -> Option<Arc<Regex>> {
    let n = regex::escape(name);
    cached_regex(&format!(
        r"(?:[(,\[]\s*(?:implicit\s+|using\s+)?{n}\s*:)|(?:(?-u:\b)(?:val|var|def|lazy\s+val)\s+{n}(?-u:\b))|(?:(?:^|[^0-9A-Za-z_$.]){n}\s*(?:=>|<-))|(?:\(\s*{n}\s*(?:,[^)]*)?\)\s*=>)"
    ))
}

/// Whether a binder in a class body's `text` sits in a block still open at its end (fork `name-matcher.ts:7807-7823`):
/// not a sibling test's `val f`, not the class's own members at its body's depth. The outermost brace (the class
/// body) is no such block.
fn binds_in_open_block(text: &str, binder: &Regex) -> bool {
    let mut block_at = vec![0usize; text.len()];
    let mut open: Vec<usize> = Vec::new();
    let mut next = 0;
    for (i, ch) in text.char_indices() {
        if ch == '{' {
            next += 1;
            open.push(next);
        } else if ch == '}' {
            open.pop();
        }
        block_at[i] = if open.len() > 1 { open.last().copied().unwrap_or(0) } else { 0 };
    }
    let live = open.get(1..).unwrap_or_default();
    binder.find_iter(text).any(|m| {
        let block = block_at.get(m.start()).copied().unwrap_or(0);
        block != 0 && live.contains(&block)
    })
}

/// The definition around `r` that binds `name` itself, or `None` (fork `scalaLocalBinder`, `name-matcher.ts:7792-7824`):
/// the innermost method or function holding the site when its text up to the site binds the name; with no function
/// around, the innermost type, when the binder sits in a block still open at the site (a test suite's body runs in
/// its class: `test("…") { forAll { (e: E, f: A => B) => f(1) } }`).
pub fn scala_local_binder(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let nodes = ctx.get_nodes_in_file(&r.file_path);
    let innermost = |kinds: &[NodeKind]| {
        nodes
            .iter()
            .filter(|f| kinds.contains(&f.kind) && f.start_line <= r.line && f.end_line >= r.line)
            .reduce(|a, b| {
                if b.end_line.saturating_sub(b.start_line) < a.end_line.saturating_sub(a.start_line) { b } else { a }
            })
    };
    let function = innermost(&SCALA_FUNCTION_KINDS);
    let scope = function.or_else(|| innermost(&SCALA_TYPE_KINDS))?;
    let from = scope.start_line.saturating_sub(1) as usize;
    let text = file_lines(ctx, &r.file_path)
        .unwrap_or_default()
        .iter()
        .skip(from)
        .take((r.line as usize).saturating_sub(from))
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let binder = binder_pattern(name)?;
    let binds = if function.is_some() { binder.is_match(&text) } else { binds_in_open_block(&text, &binder) };
    binds.then(|| scope.clone())
}
