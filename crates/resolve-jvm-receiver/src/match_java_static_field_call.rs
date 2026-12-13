//! `match_java_static_field_call`: Java's `Type.FIELD.m()`, a call on a value a type holds in a static field.

use resolve_method_on_type::TypeSearch;
use crate::java_field_signature_type::java_field_signature_type;
use crate::java_field_type::java_field_type;
use crate::java_type_ref::java_type_ref;
use crate::jvm_local_receiver_type::jvm_local_receiver_type;
use crate::jvm_type_decls::jvm_type_decls;
use crate::jvm_type_name::jvm_type_name;
use resolve_method_on_type::resolve_method_on_type;
use resolve_type_memo::SwiftMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// `Type.FIELD`, `Outer.Inner.FIELD`, `pkg.Type.FIELD` (fork `JAVA_STATIC_FIELD_RECEIVER`).
const STATIC_FIELD: &str = r"^((?:[a-z_$][\w$]*\.)*(?:[A-Z][\w$]*\.)*[A-Z][\w$]*)\.([A-Za-z_$][\w$]*)$";

/// The confidence of a method on the field's type (the fork's value).
const CONFIDENCE: f64 = 0.9;

/// The class `FIELD = new X(...)` builds in the field's declaration lines, spelled by `jvm_type_name`.
fn built_type(field: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &field.file_path)?;
    let from = (field.start_line.max(1) as usize - 1).min(lines.len());
    let to = (field.end_line.max(field.start_line) as usize).clamp(from, lines.len());
    let name = regex::escape(&field.name);
    let pattern = cached_regex(&format!(r"\b{name}\s*=\s*new\s+((?:[\w$]+\s*\.\s*)*[\w$]+)\s*(?:<[^()]*>)?\s*\("))?;
    let built: String = pattern.captures(&lines[from..to].join("\n"))?.get(1)?.as_str().split_whitespace().collect();
    jvm_type_name(&built)
}

/// The one project JVM type whose qualified name is, or ends with, `chain`; of several, the one in the call's file.
fn static_owner(chain: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let tail = format!("::{chain}");
    let mut owners = jvm_type_decls(chain.rsplit("::").next()?, ctx);
    owners.retain(|d| d.qualified_name == chain || d.qualified_name.ends_with(&tail));
    match owners.len() {
        1 => owners.pop(),
        _ => owners.into_iter().find(|d| d.file_path == r.file_path),
    }
}

/// A call on an enum constant: the constant's own method (its body's override), else its enum's, in the constant's
/// file; else the method on the enum's chain (without a Java package) and its supertypes, or no edge.
fn on_enum_constant(
    field: &Node,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let enum_qualified = &field.qualified_name[..field.qualified_name.rfind("::")?];
    let method_of = |owner: &str| {
        ctx.get_nodes_by_qualified_name(&format!("{owner}::{method}"))
            .into_iter()
            .find(|n| n.kind == NodeKind::Method && n.file_path == field.file_path)
    };
    if let Some(own) = method_of(&field.qualified_name).or_else(|| method_of(enum_qualified)) {
        return Some(Some(ResolvedRef::new(r, &own.id, CONFIDENCE, ResolvedBy::InstanceMethod)));
    }
    let segments: Vec<&str> = enum_qualified.split("::").collect();
    let packaged = segments.len() > 1 && segments[0].starts_with(|c: char| c.is_ascii_lowercase());
    let chain = segments[usize::from(packaged)..].join("::");
    Some(resolve_method_on_type(&chain, method, r, ctx, TypeSearch { memo: swift, resolver: None }, CONFIDENCE, ResolvedBy::InstanceMethod))
}

/// A call `Type.FIELD.method` (fork `matchJavaStaticFieldCall`, `name-matcher.ts:21712-21785`), Java only. `None`,
/// undecided, when the receiver is no such shape, its capitalized head is a local or a field, the owner is not one
/// project type (nor one in the call's file), `FIELD` is a nested type (`Outer.Inner.m` is a static call), or the
/// owner declares no field, constant or enum constant `FIELD` in its own file. `Some(None)` when the owner is a
/// library type, or the field's value is one. Otherwise an enum constant's own method, else its enum's (and the enum's
/// supertypes'); a field's `new X(...)` initializer's `X`, else its declared type: the method there (0.9,
/// instance-method), else no edge.
///
/// Not ported: inherited static fields, the method of an anonymous class the field is initialized with, and Kotlin's
/// `INSTANCE` and `Companion` as Java writes them.
pub(crate) fn match_java_static_field_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Java {
        return None;
    }
    let captures = cached_regex(STATIC_FIELD)?.captures(receiver)?;
    let (owner_written, field_name) = (captures.get(1)?.as_str(), captures.get(2)?.as_str());
    let head = owner_written.split('.').next()?;
    if head.starts_with(|c: char| c.is_ascii_uppercase())
        && (jvm_local_receiver_type(head, r, ctx).is_some() || java_field_type(head, r, ctx).is_some())
    {
        return None;
    }
    let Some(chain) = java_type_ref(&jvm_type_name(owner_written)?, &r.file_path, ctx) else {
        return Some(None);
    };
    let owner = static_owner(&chain, r, ctx)?;
    let member = format!("{}::{field_name}", owner.qualified_name);
    if jvm_type_decls(field_name, ctx).iter().any(|n| n.qualified_name == member) {
        return None;
    }
    let field = ctx.get_nodes_by_qualified_name(&member).into_iter().find(|n| {
        n.file_path == owner.file_path && matches!(n.kind, NodeKind::Field | NodeKind::Constant | NodeKind::EnumMember)
    })?;
    if field.language != Language::Java {
        return None;
    }
    if field.kind == NodeKind::EnumMember {
        return on_enum_constant(&field, method, r, ctx, swift);
    }
    let on = |chain: &str| resolve_method_on_type(chain, method, r, ctx, TypeSearch { memo: swift, resolver: None }, CONFIDENCE, ResolvedBy::InstanceMethod);
    let built = built_type(&field, ctx).and_then(|t| java_type_ref(&t, &field.file_path, ctx));
    if let Some(found) = built.and_then(|c| on(&c)) {
        return Some(Some(found));
    }
    let declared = java_field_signature_type(&field).and_then(|t| java_type_ref(&t, &field.file_path, ctx));
    Some(declared.and_then(|c| on(&c)))
}
