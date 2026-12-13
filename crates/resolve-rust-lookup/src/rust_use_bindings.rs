//! `rust_use_bindings`: every name a Rust file's `use`s bind, read once per file.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use resolve_scope_data::RustUseBinding;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_blocks::rust_inner_block_at;
use resolve_rust_tokens::split_rust_top_level;
use resolve_base_cache::owned_captures;
use resolve_rust_context::RustCx;

// Reuse the compiled regex to avoid per-file compilation; a compile error yields no bindings.
// Cap each matched use tree at 2000 characters to bound per-statement parsing work.
static USE_PATH: LazyLock<Result<regex::Regex, regex::Error>> =
    LazyLock::new(|| regex::Regex::new(r"(?:^|[;{}\s])use\s+([^;]{1,2000});"));

/// Each name `file`'s `use`s bind, with the paths in the order the `use`s are written (the fork's `rustUseBindings`):
/// a glob or `as _` binds no name, and a name one `use` binds twice keeps its first path. Read once per memo;
/// `None` for a file the context cannot read.
pub(crate) fn rust_use_bindings(
    file: &str,
    cx: RustCx,
) -> Option<Arc<HashMap<String, Vec<RustUseBinding>>>> {
    if let Some(hit) = cx.memo.use_bindings.get(file) {
        return hit;
    }
    let bindings = rust_scopes_of(file, cx).map(|scopes| {
        let mut bindings: HashMap<String, Vec<RustUseBinding>> = HashMap::new();
        let Ok(re) = USE_PATH.as_ref() else {
            return Arc::new(bindings);
        };
        for m in re.captures_iter(&scopes.code) {
            let (Some(whole), Some(tree)) = (m.get(0), m.get(1)) else {
                continue;
            };
            let block = rust_inner_block_at(&scopes, whole.start());
            let mut bound = Vec::new();
            expand(tree.as_str(), &[], &mut bound);
            let mut seen = Vec::<&str>::new();
            for (name, path) in &bound {
                if seen.contains(&name.as_str()) {
                    continue;
                }
                seen.push(name);
                bindings
                    .entry(name.clone())
                    .or_default()
                    .push(RustUseBinding {
                        path: path.clone(),
                        block,
                    });
            }
        }
        Arc::new(bindings)
    });
    cx.memo.use_bindings.put(file.to_string(), bindings)
}

/// Every (bound name, path) of one use tree, depth first. A subtree whose braces cannot be sliced binds nothing.
fn expand(tree: &str, prefix: &[String], bound: &mut Vec<(String, Vec<String>)>) {
    let text = tree.trim().trim_start_matches("::");
    if let Some(open) = text.find('{') {
        let Some(inner) = text
            .len()
            .checked_sub(1)
            .and_then(|end| text.get(open + 1..end))
        else {
            return;
        };
        let mut head = prefix.to_vec();
        head.extend(
            text[..open]
                .trim()
                .trim_end_matches("::")
                .split("::")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
        );
        for t in split_rust_top_level(inner, b',') {
            expand(t, &head, bound);
        }
        return;
    }
    let Some(m) = owned_captures(
        r"^((?:[A-Za-z_]\w*\s*::\s*)*)([A-Za-z_]\w*|\*)(?:\s+as\s+([A-Za-z_]\w*))?$",
        text,
    ) else {
        return;
    };
    if m[2] == "*" || m[3] == "_" {
        return;
    }
    let mut path = prefix.to_vec();
    path.extend(
        m[1].split("::")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from),
    );
    if m[2] != "self" {
        path.push(m[2].clone());
    }
    let name = if m[3].is_empty() {
        match path.last() {
            Some(last) => last.clone(),
            None => return,
        }
    } else {
        m[3].clone()
    };
    bound.push((name, path));
}
