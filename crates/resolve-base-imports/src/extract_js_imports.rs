//! `extract_js_imports`: the import mappings of JS/TS text.

use super::strip_js_comments::clean_specifier_list;
use super::extract_require_mappings::extract_require_mappings;
use super::find_es_imports::find_es_imports;
use super::parse_specifier::parse_specifier;
use super::parse_specifier::split_specifier_list;
use super::strip_js_comments::without_jsdoc_prefixes;
use resolve_base_model::types::ImportMapping;

fn binding(
    local: &str,
    exported: &str,
    source: &str,
    is_default: bool,
    is_namespace: bool,
) -> ImportMapping {
    ImportMapping {
        local_name: local.into(),
        exported_name: exported.into(),
        source: source.into(),
        is_default,
        is_namespace,
        resolved_path: None,
    }
}

/// The mappings of every ES import (default, named, namespace) and then every `require` binding. Comments inside a
/// braced list are stripped first so a comma in one cannot split it (only the list: this also runs over whole
/// single-file components, where a file-wide comment scan would desync on markup like `Don't`). A JSDoc `@import`
/// tag's list loses its ` * ` line prefixes. `{ default as X }` is the default import spelled as a named one.
pub(super) fn extract_js_imports(content: &str) -> Vec<ImportMapping> {
    let mut out = Vec::new();
    for found in find_es_imports(content) {
        if let Some(default) = &found.default {
            out.push(binding(default, "default", &found.source, true, false));
        }
        if let Some(named) = &found.named {
            let jsdoc = content[..found.start].ends_with('@');
            let list = if jsdoc {
                without_jsdoc_prefixes(named)
            } else {
                named.clone()
            };
            for item in split_specifier_list(&clean_specifier_list(&list)) {
                if let Some(spec) = parse_specifier(item) {
                    let is_default = spec.imported == "default";
                    out.push(binding(
                        &spec.local,
                        &spec.imported,
                        &found.source,
                        is_default,
                        false,
                    ));
                }
            }
        }
        if let Some(namespace) = &found.namespace {
            out.push(binding(namespace, "*", &found.source, false, true));
        }
    }
    out.extend(extract_require_mappings(content));
    out
}
