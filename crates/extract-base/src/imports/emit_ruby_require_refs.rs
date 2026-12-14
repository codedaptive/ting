//! Ruby `require` / `require_relative` link the required file (f2b04c92 tree-sitter.ts:5122-5159).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// `require "sidekiq/fetch"` is load-path-relative and suffix-matched; `require_relative "../foo"` resolves against
/// this file's folder. The path gets `.rb` so it resolves to the file node. A bare gem or stdlib require (no `/`)
/// is external and links nothing.
pub(crate) fn emit_ruby_require_refs(ctx: &mut NativeWalker, node: Node) {
    let children = named_children(node);
    let method = children
        .iter()
        .find(|c| c.kind() == "identifier")
        .map_or("", |m| ctx.walk_source().node_text(*m));
    if !matches!(method, "require" | "require_relative") {
        return;
    }
    let content = children
        .iter()
        .find(|c| c.kind() == "argument_list")
        .and_then(|args| named_children(*args).into_iter().find(|c| c.kind() == "string"))
        .and_then(|string| named_children(string).into_iter().find(|c| c.kind() == "string_content"));
    let required = content.map_or("", |c| ctx.walk_source().node_text(c).trim());
    if required.is_empty() {
        return;
    }
    let mut path = match method {
        "require_relative" => {
            let folder = ctx.file_path.rfind('/').map_or("", |at| &ctx.file_path[..at]);
            normalize_posix(&match folder {
                "" => required.to_string(),
                _ => format!("{folder}/{required}"),
            })
        }
        _ => required.to_string(),
    };
    if !path.contains('/') {
        return;
    }
    if !path.ends_with(".rb") {
        path.push_str(".rb");
    }
    ctx.add_ref(path, EdgeKind::Imports, node);
}

fn named_children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

/// Node's `path.posix.normalize`: `.` segments and repeated slashes dropped, `..` folded into its parent where one
/// exists, a trailing slash kept.
fn normalize_posix(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." if segments.last().is_some_and(|last| *last != "..") => {
                segments.pop();
            }
            ".." if absolute => {}
            _ => segments.push(segment),
        }
    }
    let mut normalized = segments.join("/");
    if absolute {
        normalized.insert(0, '/');
    }
    if path.ends_with('/') && !normalized.is_empty() && !normalized.ends_with('/') {
        normalized.push('/');
    }
    if normalized.is_empty() {
        normalized.push_str(if absolute { "/" } else { "." });
    }
    normalized
}
