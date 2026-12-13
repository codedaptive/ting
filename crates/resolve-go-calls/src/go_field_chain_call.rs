//! `go_field_chain_call`: a Go call through a field of a typed base, `base.field.Method()`.

use std::sync::LazyLock;

use regex::Regex;

use resolve_syntax::cached_bytes_regex;
use resolve_go_types::{go_declared_type_package, go_has_no_project_methods, go_method_on_type, is_go_builtin_field_type};
use resolve_go_values::go_valued_has_no_project_methods;
use resolve_go_packages::{go_import_package_dir, go_package_dir};
use resolve_go_memo::GoMemo;
use resolve_rank::prefer_call_site_file;
use crate::infer_go_local_receiver::infer_go_local_receiver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

// The fork's `/\/\/.*$/` and `/\/\*.*?\*\//g` (name-matcher.ts:29257): a JS `.` stops at `\n`, `\r`, U+2028 and
// U+2029, and `$` is the end of the line.
static LINE_COMMENT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"//[^\n\r\x{2028}\x{2029}]*$").ok());
static BLOCK_COMMENT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"/\*[^\n\r\x{2028}\x{2029}]*?\*/").ok());

/// The Go call `base.field.method` (fork `matchGoFieldChainCall`, name-matcher.ts:29209-29289): `base`'s type from
/// its declaration in scope (`infer_go_local_receiver`), the field's type from the declaration lines of the struct
/// that type names, then `method` on the field's type in the package that declares it, at 0.85 instance-method. The
/// struct is looked for in the base's package (the asserted type's, else the one its declaration's qualifier names;
/// any same-named struct when that package has none and the base was not asserted), the call site's file first.
/// Each declaration line is read with its `//` comment cut first, then each same-line `/* */` (the fork's order, so
/// `/* a // b */ conn *T` loses its field). `None` for a chain of other than two segments, an untyped base, a base
/// asserted to a type with no project method or declared or valued as a type from outside the project, and for a
/// field whose type is builtin, from a package outside the project, an alias of an outside type, or lacks `method`.
pub(crate) fn go_field_chain_call(
    receiver_chain: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let (base, field) = receiver_chain.split_once('.')?;
    if base.is_empty() || field.is_empty() || field.contains('.') {
        return None;
    }
    let (base_type, decl) = infer_go_local_receiver(base, r, ctx, go);
    let base_type = base_type?;
    let asserted = match decl.asserted {
        Some(None) => return None,
        Some(Some(a)) => Some(a),
        None => None,
    };
    if let Some(Some(declared)) = &decl.declared {
        if go_has_no_project_methods(declared, r, ctx, go) {
            return None;
        }
    }
    if let Some(Some(valued)) = &decl.valued {
        if go_valued_has_no_project_methods(valued, ctx, go) {
            return None;
        }
    }
    // The fork's `\b<field>\s+\*?\[?\]?([A-Za-z_][\w.]*)` (:29233), its `\b` and `\w` ASCII.
    let pattern = format!(r"(?-u:\b){}\s+\*?\[?\]?([A-Za-z_][A-Za-z0-9_.]*)", regex::escape(field));
    let field_type = cached_bytes_regex(&pattern)?;
    let struct_name = asserted.as_ref().map_or(base_type.as_str(), |a| a.name.as_str());
    let mut structs: Vec<Node> = ctx
        .get_nodes_by_name(struct_name)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Class) && n.language == Language::Go)
        .collect();
    // Go type names repeat across packages; the struct the base's own package declares is the one its type means.
    let base_pkg = match &asserted {
        Some(a) => Some(a.dir.clone()),
        None => go_declared_type_package(decl.raw.as_deref(), decl.file.as_deref().unwrap_or(&r.file_path), ctx, go),
    };
    let declared: Vec<Node> =
        structs.iter().filter(|n| Some(go_package_dir(&n.file_path)) == base_pkg).cloned().collect();
    if !declared.is_empty() || asserted.is_some() {
        structs = declared;
    }
    for s in prefer_call_site_file(structs, &r.file_path) {
        let Some(source) = ctx.read_file(&s.file_path).filter(|text| !text.is_empty()) else {
            continue;
        };
        let skip = (s.start_line as usize).saturating_sub(1);
        let lines = source.split('\n').skip(skip).take((s.end_line as usize).saturating_sub(skip));
        for raw_type in lines.filter_map(|line| field_type_on(line, &field_type)) {
            if let Some(found) = method_on_field_type(&raw_type, method, &s, r, ctx, go) {
                return Some(found);
            }
        }
    }
    None
}

/// The type `field_type` captures on `line` once its comments are cut.
fn field_type_on(line: &str, field_type: &regex::bytes::Regex) -> Option<String> {
    let (Some(line_comment), Some(block_comment)) = (LINE_COMMENT.as_ref(), BLOCK_COMMENT.as_ref()) else {
        return None;
    };
    let code = line_comment.replace(line, "");
    let code = block_comment.replace_all(&code, "");
    let captured = field_type.captures(code.as_bytes())?.get(1)?;
    Some(String::from_utf8_lossy(captured.as_bytes()).into_owned())
}

/// `method` on the field type `raw_type` read in struct `s`'s declaration (fork name-matcher.ts:29266-29288): a bare
/// type in the package Go reads it from (`bare_type_dir`), a qualified one only in a project package its file imports.
fn method_on_field_type(
    raw_type: &str,
    method: &str,
    s: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    let pkg_dir = match raw_type.split_once('.') {
        None => go.packages.bare_type_dir(ctx, raw_type, &s.file_path),
        Some((qualifier, _)) => go_import_package_dir(ctx, &go.packages, qualifier, &s.file_path).flatten(),
    }?;
    let field_type = raw_type.rsplit('.').next()?;
    if !field_type.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') || is_go_builtin_field_type(field_type) {
        return None;
    }
    let in_struct_file = UnresolvedRef { file_path: s.file_path.clone(), ..r.clone() };
    if go_has_no_project_methods(raw_type, &in_struct_file, ctx, go) {
        return None;
    }
    go_method_on_type(field_type, method, r, ctx, go, Some(&pkg_dir), 0.85, ResolvedBy::InstanceMethod, 0)
}
