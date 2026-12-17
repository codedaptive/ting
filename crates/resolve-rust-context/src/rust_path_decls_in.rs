//! `rust_path_decls_in`: a file's own `#[path = "…"] mod name;` declarations.

use std::sync::{Arc, OnceLock};

use resolve_base_paths::{escapes_root, normalize_path};
use ::strip_comments_rust::blank_rust_code;
use regex::Regex;

use crate::is_rust_target_root::is_rust_target_root;
use resolve_rust_layout::rust_attributes_before;
use resolve_rust_layout::rust_join;
use resolve_rust_layout::rust_parent_dir;
use resolve_scope_data::RustPathDecl;
use resolve_rust_uses::rust_block_at;
use crate::rust_uses_of::rust_uses_of;
use crate::rust_cx::RustCx;

/// One compiled pattern per rule the fork writes as a regex literal (fork 4fdda779 name-matcher.ts:10106-10138).
struct Patterns {
    /// Both attribute forms write `path =`: `#[path = "…"]`, `#[cfg_attr(…, path = "…")]`.
    path_eq: Regex,
    /// An out-of-line module declaration, `pub(crate) mod name;`, from its visibility; group 1 is the `mod` keyword.
    mod_decl: Regex,
    plain: Regex,
    cfg_attr: Regex,
}

fn patterns() -> &'static Patterns {
    static RE: OnceLock<Patterns> = OnceLock::new();
    RE.get_or_init(|| Patterns {
        path_eq: Regex::new(r"\bpath\s*=").expect("literal regex"),
        mod_decl: Regex::new(r"(?:\bpub(?:\s*\([^()]*\))?\s+)?\b(mod)\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)\s*;")
            .expect("literal regex"),
        plain: Regex::new(r#"^#\s*\[\s*path\s*=\s*"([^"]*)"\s*\]$"#).expect("literal regex"),
        cfg_attr: Regex::new(r"(?s)^#\s*\[\s*cfg_attr\b.*\bpath\s*=").expect("literal regex"),
    })
}

/// How many braces are open at `at` in blanked `code` (fork 4fdda779 `rustBraceDepth`, name-matcher.ts:10164-10173).
fn rust_brace_depth(code: &str, at: usize) -> usize {
    code.as_bytes()[..at].iter().fold(0, |depth, &c| match c {
        b'{' => depth + 1,
        b'}' => depth.saturating_sub(1),
        _ => depth,
    })
}

/// What the attributes written before the declaration at `at` say it loads: `None` with no `path` attribute,
/// `Some(None)` when only a `cfg_attr` sets one, else the farthest plain `#[path]`'s text with `\` read as `/`.
fn attribute_target(src: &str, code: &str, at: usize) -> Option<Option<String>> {
    let mut target = None;
    for (from, to) in rust_attributes_before(code, at) {
        let raw = src.get(from..to).unwrap_or_default();
        if let Some(c) = patterns().plain.captures(raw) {
            target = Some(Some(c[1].replace('\\', "/")));
        } else if target.is_none() && patterns().cfg_attr.is_match(raw) {
            target = Some(None);
        }
    }
    target
}

/// The directory a `#[path]` at `at` is read from: the file's own, or inside an inline module that module's own (the
/// file's directory for a `mod.rs` or a crate root, else the directory named after the file), then the inline
/// modules' names, outermost first.
fn decl_base(file: &str, code: &str, at: usize, cx: RustCx) -> String {
    let base = rust_parent_dir(file).to_string();
    // Only a declaration inside braces (an inline module's, or a macro's) needs the file's block layout.
    if rust_brace_depth(code, at) == 0 {
        return base;
    }
    let blocks = &rust_uses_of(file, cx).blocks;
    let mut names = Vec::new();
    let mut at_block = rust_block_at(blocks, at);
    while let Some(b) = at_block.and_then(|i| blocks.get(i)) {
        names.push(b.name.as_str());
        at_block = b.parent;
    }
    if names.is_empty() {
        return base;
    }
    let is_mod = file == "mod.rs" || file.ends_with("/mod.rs");
    let mut base = match file.strip_suffix(".rs") {
        Some(stem) if !is_mod && !is_rust_target_root(file, cx) => stem.to_string(),
        _ => base,
    };
    for name in names.iter().rev() {
        base = rust_join(&base, name);
    }
    base
}

/// The project file `target` names from `base`; `None` for an absolute path (`/x`, `C:x`) or one leaving the project.
/// Absoluteness is tested before normalizing, since `normalize_path` drops a leading `/`.
fn decl_load(base: &str, target: &str) -> Option<String> {
    let t = target.as_bytes();
    if t.first() == Some(&b'/') || (t.len() > 1 && t[0].is_ascii_alphabetic() && t[1] == b':') {
        return None;
    }
    let joined = normalize_path(&rust_join(base, target));
    (!escapes_root(&joined)).then_some(joined)
}

fn read_path_decls(file: &str, cx: RustCx) -> Vec<RustPathDecl> {
    if !file.ends_with(".rs") {
        return Vec::new();
    }
    let Some(src) = cx.ctx.read_file(file).filter(|src| patterns().path_eq.is_match(src)) else {
        return Vec::new();
    };
    let code = blank_rust_code(&src);
    let mut decls = Vec::new();
    for m in patterns().mod_decl.captures_iter(&code) {
        let (Some(whole), Some(kw), Some(name)) = (m.get(0), m.get(1), m.get(2)) else { continue };
        let Some(target) = attribute_target(&src, &code, whole.start()) else { continue };
        let at = kw.start();
        let base = decl_base(file, &code, at, cx);
        let target = target.and_then(|t| decl_load(&base, &t));
        decls.push(RustPathDecl { file: file.to_string(), at, name: name.as_str().to_string(), target });
    }
    decls
}

/// A file's own `#[path = "…"] mod name;` declarations, read once per memo (fork 4fdda779
/// name-matcher.ts:10108-10162). The attribute's path is relative to the directory of the file it is written in, or,
/// inside an inline `mod`, to that module's own directory (the Rust Reference, "The path attribute"). Comments and
/// strings are blanked before the declarations are read; the attributes' text is read from the source as written.
pub fn rust_path_decls_in(file: &str, cx: RustCx) -> Arc<Vec<RustPathDecl>> {
    if let Some(hit) = cx.memo.path_decls.get(file) {
        return hit;
    }
    cx.memo.path_decls.put(file.to_string(), Arc::new(read_path_decls(file, cx)))
}
