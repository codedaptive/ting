//! `rust_trait_implemented`: direct and bounded blanket impls for provided trait methods.

use resolve_rust_impls::parse_rust_impl_header;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_bindings::rust_bounds_of;
use resolve_rust_types::rust_path_head;
use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::NodeKind;

pub(crate) fn rust_trait_implemented(
    trait_name: &str,
    trait_file: Option<&str>,
    name: Option<&str>,
    files: &[String],
    receiver_traits: &[String],
    cx: RustCx,
    depth: usize,
) -> bool {
    let mut sources = files.to_vec();
    if let Some(file) = trait_file.filter(|file| !sources.iter().any(|f| f == file)) {
        sources.push(file.to_string());
    }
    for file in sources {
        let Some(scopes) = rust_scopes_of(&file, cx) else {
            continue;
        };
        for b in &scopes.impls {
            if b.is_trait {
                continue;
            }
            let Some(h) = parse_rust_impl_header(&scopes.code[b.at..b.from])
                .filter(|h| h.trait_name == trait_name)
            else {
                continue;
            };
            if name == Some(h.self_ty.as_str()) {
                return true;
            }
            let Some(bounds) = rust_bounds_of(&h.self_ty, &[(&b.generics, &b.where_clause)]) else {
                continue;
            };
            let meets = bounds.iter().all(|bound| {
                let Some((_, head, _)) = rust_path_head(bound) else {
                    return false;
                };
                if matches!(
                    head.as_str(),
                    "Send" | "Sync" | "Unpin" | "Sized" | "Copy" | "UnwindSafe" | "RefUnwindSafe"
                ) || receiver_traits
                    .iter()
                    .any(|t| rust_path_head(t).is_some_and(|(_, n, _)| n == head))
                {
                    return true;
                }
                // Bound recursive blanket-bound checks so cyclic evidence alone cannot prove an impl.
                if name.is_none() || depth >= 2 {
                    return false;
                }
                let declared = cx
                    .ctx
                    .get_nodes_by_name(&head)
                    .into_iter()
                    .find(|n| n.kind == NodeKind::Trait && n.language == Language::Rust);
                rust_trait_implemented(
                    &head,
                    declared.as_ref().map(|n| n.file_path.as_str()),
                    name,
                    files,
                    receiver_traits,
                    cx,
                    depth + 1,
                )
            });
            if meets {
                return true;
            }
        }
    }
    false
}
