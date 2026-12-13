//! `resolve_razor_using`: a Razor simple name through its file's `@using` namespaces.

use crate::razor_usings::razor_usings;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::Language;
use shared_model::Node;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// For a Razor reference by a name with no `.` or `::`, the one node whose qualified name is `<ns>::<name>` over the
/// file's `@using` namespaces (`razor_usings`), at 0.9 by import (fork `resolveRazorUsing`, index.ts:3938-3955):
/// `CatalogBrand` with `@using BlazorShared.Models` is `BlazorShared.Models::CatalogBrand`, not a namesake in another
/// namespace. No node, or more than one, leaves the name to the later steps. Each file's namespaces are read once and
/// kept in `usings`, by file path (fork `razorUsingsCache`, index.ts:3910-3911, :3927).
pub fn resolve_razor_using(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    usings: &Mutex<HashMap<String, Arc<Vec<String>>>>,
) -> Option<ResolvedRef> {
    let name = &r.reference_name;
    if r.language != Language::Razor || name.contains('.') || name.contains("::") {
        return None;
    }
    let mut found: Vec<Node> = Vec::new();
    for namespace in file_usings(&r.file_path, ctx, usings).iter() {
        for candidate in ctx.get_nodes_by_qualified_name(&format!("{namespace}::{name}")) {
            if !found.iter().any(|f| f.id == candidate.id) {
                found.push(candidate);
            }
        }
    }
    match found.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.9, ResolvedBy::Import)),
        _ => None,
    }
}

/// The namespaces `usings` keeps for `file`, read with `razor_usings` and kept there the first time.
fn file_usings(
    file: &str,
    ctx: &dyn ResolutionContext,
    usings: &Mutex<HashMap<String, Arc<Vec<String>>>>,
) -> Arc<Vec<String>> {
    if let Some(known) = usings.lock().unwrap_or_else(PoisonError::into_inner).get(file) {
        return Arc::clone(known);
    }
    let read = Arc::new(razor_usings(file, ctx));
    usings.lock().unwrap_or_else(PoisonError::into_inner).insert(file.to_owned(), Arc::clone(&read));
    read
}
