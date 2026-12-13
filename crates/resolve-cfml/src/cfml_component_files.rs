//! `cfml_component_files`: the indexed `.cfc` files a CFML component path names.

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

/// The directory part of `path`, with its trailing `/` (`""` for a file at the root).
fn dir_of(path: &str) -> &str {
    path.rfind('/').map_or("", |slash| &path[..=slash])
}

/// The indexed `.cfc` files that `dotted` (`framework.one`, `../base`, `Base`) names, written in `from` (fork
/// `cfmlComponentFiles`, `name-matcher.ts:8800-8818`): the files of the class nodes named like its last segment; for
/// a one-segment path, those in `from`'s directory if any, else all; for a longer one, those whose path ends in the
/// longest run of trailing segments (`/framework/one.cfc`, then `/one.cfc`), case aside, else all. The last segment
/// is looked up case aside (`ctx.shared_nodes_by_lower_name`, the fork's `getNodesByLowerName`, :8803). Files come in
/// index order, each once.
pub(crate) fn cfml_component_files(dotted: &str, from: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let segments: Vec<&str> = dotted.split(['.', '/']).filter(|s| !s.is_empty()).collect();
    let Some(last) = segments.last() else {
        return Vec::new();
    };
    let mut files: Vec<String> = Vec::new();
    for n in ctx.shared_nodes_by_lower_name(last).iter() {
        if n.kind == NodeKind::Class && n.file_path.to_lowercase().ends_with(".cfc") && !files.contains(&n.file_path) {
            files.push(n.file_path.clone());
        }
    }
    if segments.len() == 1 {
        let local: Vec<String> = files.iter().filter(|f| dir_of(f) == dir_of(from)).cloned().collect();
        return if local.is_empty() { files } else { local };
    }
    for take in (1..=segments.len()).rev() {
        let suffix = format!("/{}.cfc", segments[segments.len() - take..].join("/").to_lowercase());
        let hits: Vec<String> =
            files.iter().filter(|f| format!("/{}", f.to_lowercase()).ends_with(&suffix)).cloned().collect();
        if !hits.is_empty() {
            return hits;
        }
    }
    files
}
