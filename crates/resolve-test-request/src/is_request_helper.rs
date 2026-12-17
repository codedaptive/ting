//! `is_request_helper`: whether a `$this->name(` call is a project's own request helper (fork 4fdda779,
//! tier-synthesizer.ts:1058-1085).

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::test_request_path::TEST_VERBS;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_files::is_test_path;
use ::shared_model::{Language, NodeKind};

/// Whether `name` is a PHP method defined in a test file whose body makes a Laravel request, directly or through
/// one more `$this->helper(…)` (koel's `getAs` → `jsonAs` → `$this->json($method, $uri)`); the name alone never
/// decides it. `memo` holds the answers, except a "no" found below depth 0; `depth` is 0 for a call site (4fdda779 :1058-1085).
pub(crate) fn is_request_helper(
    ctx: &dyn ResolutionContext,
    name: &str,
    memo: &mut HashMap<String, bool>,
    depth: u32,
) -> bool {
    if let Some(&known) = memo.get(name) {
        return known;
    }
    memo.insert(name.to_string(), false); // cycle guard
    let mut ok = false;
    for node in ctx.get_nodes_by_name(name) {
        if node.kind != NodeKind::Method
            || node.language != Language::Php
            || !is_test_path(&node.file_path)
        {
            continue;
        }
        let Some(lines) = ctx.read_lines(&node.file_path) else {
            continue;
        };
        let start = (node.start_line as usize).saturating_sub(1);
        let end = (node.end_line as usize).min(lines.len());
        let body = lines
            .get(start..end)
            .map(|body| body.join("\n"))
            .unwrap_or_default();
        ok = request_in_body().is_match(&body)
            || (depth == 0
                && this_call().captures_iter(&body).any(|call| {
                    &call[1] != name && is_request_helper(ctx, &call[1], memo, depth + 1)
                }));
        if ok {
            break;
        }
    }
    // A depth-limited "no" is not final; only remember it at the top level.
    if ok || depth == 0 {
        memo.insert(name.to_string(), ok);
    } else {
        memo.remove(name);
    }
    ok
}

/// A Laravel request made in a method body: the call a request helper must end in (4fdda779 :935-936).
fn request_in_body() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(
            r"->\s*(?:(?:{TEST_VERBS})(?:Json)?|json|call)\s*\("
        ))
        .expect("literal regex")
    })
}

/// `$this->name(`, the call one level down (4fdda779 :1076).
fn this_call() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\$this\s*->\s*([0-9A-Za-z_]+)\s*\(").expect("literal regex"))
}
