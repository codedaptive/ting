//! Rust's handler, service, model and module conventions, in fork priority order.

use crate::pick_rust_name::pick_rust_name;
use crate::resolve_rust_module::resolve_rust_module;
use resolve_rust_scope::is_rust_name_in_scope;
use resolve_rust_context::RustCx;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::NodeKind;

const HANDLER_DIRS: &[&str] = &["/handlers/", "/handler/", "/api/", "/routes/", "/controllers/"];
const SERVICE_DIRS: &[&str] = &["/services/", "/service/", "/repository/", "/domain/"];
const MODEL_DIRS: &[&str] = &["/models/", "/model/", "/entities/", "/entity/", "/domain/", "/types/"];

pub(crate) fn resolve_rust(r: &UnresolvedRef, cx: RustCx) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    // Fork confidence weights give handler and service conventions 0.8 and the broader model-name guess 0.7;
    // the first successful convention wins here, regardless of its weight.
    let conventions: [(bool, &[NodeKind], &[&str], f64); 3] = [
        (name.ends_with("_handler") || name.starts_with("handle_"), &[NodeKind::Function], HANDLER_DIRS, 0.8),
        (name.ends_with("Service") || name.ends_with("Repository"), &[NodeKind::Struct, NodeKind::Trait], SERVICE_DIRS, 0.8),
        (name.len() > 1 && name.starts_with(|c: char| c.is_ascii_uppercase())
            && name.bytes().all(|c| c.is_ascii_alphabetic()), &[NodeKind::Struct], MODEL_DIRS, 0.7),
    ];
    for (matches, kinds, dirs, confidence) in conventions {
        if !matches {
            continue;
        }
        let Some(id) = pick_rust_name(r, kinds, dirs, cx) else {
            continue;
        };
        // Repeat the fork's outer gate, accepting a picked id whose node is no longer present.
        if cx.ctx.get_node_by_id(&id).is_none_or(|node| is_rust_name_in_scope(&node, r, cx)) {
            return Some(ResolvedRef::new(r, &id, confidence, ResolvedBy::Framework));
        }
    }
    if !name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
        let (id, workspace) = resolve_rust_module(name, cx)?;
        // The fork weights a manifest-backed workspace crate above a local module-name guess.
        return Some(ResolvedRef::new(r, &id, if workspace { 0.95 } else { 0.6 }, ResolvedBy::Framework));
    }
    None
}
