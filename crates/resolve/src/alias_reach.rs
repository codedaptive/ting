use std::collections::{BTreeSet, HashMap, HashSet};

use crate::import_language::import_language;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::{JsImportResolver, REEXPORT_MAX_DEPTH};
use ::resolve_base::types::ReExport;
use ::shared::Language;

pub(crate) fn add_aliases(
    ctx: &dyn ResolutionContext,
    resolver: &JsImportResolver,
    paths: &HashMap<String, HashSet<String>>,
    seeds: HashSet<String>,
    import_keys: &HashSet<String>,
    parked: &mut BTreeSet<String>,
) {
    let mut visited = HashSet::new();
    let tails: Vec<_> = paths.keys().chain(import_keys).map(String::as_str).collect();
    let mut frontier = ctx.files_with_failed_imports(&tails);
    frontier.extend(seeds.iter().flat_map(|path| ctx.files_importing(path)));
    for _ in 0..REEXPORT_MAX_DEPTH {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for file in frontier {
            if !visited.insert(file.clone()) {
                continue;
            }
            let Some(language) = import_language(ctx, &file) else {
                continue;
            };
            if language == Language::Rust {
                continue;
            }
            collect_bindings(ctx, resolver, &file, language, paths, parked);
            if resolver.file_re_exports(ctx, &file, language).iter()
                .any(|export| matches!(export, ReExport::Wildcard { .. }))
            {
                next.extend(ctx.files_importing(&file));
            }
        }
        frontier = next;
    }
}

fn collect_bindings(
    ctx: &dyn ResolutionContext,
    resolver: &JsImportResolver,
    file: &str,
    language: Language,
    paths: &HashMap<String, HashSet<String>>,
    parked: &mut BTreeSet<String>,
) {
    for binding in resolver.file_imports(ctx, file, language).iter() {
        if binding.local_name == binding.exported_name {
            continue;
        }
        let Some(targets) = paths.get(binding.exported_name.as_str()) else {
            continue;
        };
        let Some(source) = resolver.resolve_path(ctx, &binding.source, file, language) else {
            continue;
        };
        if resolver
            .wildcard_chain(ctx, &source, language)
            .iter()
            .any(|file| targets.contains(file))
        {
            parked.insert(binding.local_name.clone());
        }
    }
}
