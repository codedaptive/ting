use crate::DefinitionChange;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::{python_star_allows, ExportWant, JsImportResolver};
use ::resolve_base::import_text::extract_re_exports;
use ::resolve_base::types::ReExport;
use ::shared::{Language, NodeKind};
use std::collections::HashSet;

fn sources(exports: &[ReExport]) -> HashSet<&str> {
    exports.iter().filter_map(|export| match export {
        ReExport::Wildcard { source } => Some(source.as_str()),
        _ => None,
    }).collect()
}

pub(crate) fn wildcard_reach_names(
    ctx: &dyn ResolutionContext,
    resolver: &JsImportResolver,
    change: &DefinitionChange,
    language: Language,
    before_text: &str,
) -> Vec<(String, String)> {
    let path = &change.path;
    let removed = change.after.is_empty();
    let before = extract_re_exports(before_text, language);
    let after = (!removed).then(|| resolver.file_re_exports(ctx, path, language)).unwrap_or_default();
    let mut names = Vec::new();
    for source in sources(&before).symmetric_difference(&sources(&after)) {
        let Some(file) = resolver.resolve_path(ctx, source, path, language) else {
            continue;
        };
        names.extend(source_names(ctx, resolver, &file, language));
    }
    names
}

fn source_names(
    ctx: &dyn ResolutionContext,
    resolver: &JsImportResolver,
    file: &str,
    language: Language,
) -> Vec<(String, String)> {
    let candidates: HashSet<_> = resolver
        .wildcard_chain(ctx, file, language)
        .into_iter()
        .flat_map(|path| ctx.get_nodes_in_file(&path))
        .filter(|node| !matches!(node.kind, NodeKind::File | NodeKind::Import))
        .map(|node| node.name)
        .collect();
    let mut names = Vec::new();
    for name in candidates {
        if file.ends_with(".py") && !python_star_allows(file, &name, ctx) {
            continue;
        }
        let want = ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: name,
            member_name: None,
        };
        if let Some(node) = resolver.find_exported_symbol(ctx, file, &want, language, &mut HashSet::new(), 1) {
            names.push((node.name, node.file_path));
        }
    }
    names
}
