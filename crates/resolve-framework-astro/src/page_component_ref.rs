//! A file-routed page's reference to the component its file is (fork 4fdda779
//! src/resolution/frameworks/page-component.ts:1-35): the single-file-component extractor gives each file one
//! component named after the file, and the route names it with a `calls` reference, as a Next.js page names its
//! default export.

use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, ReferenceKind};

/// A `calls` reference from `route` to its file's component, on line 1 column 0, with the name as its one candidate.
pub(crate) fn page_component_ref(route: &Node, extension: &str, language: Language) -> UnresolvedRef {
    let name = page_component_name(&route.file_path, extension);
    UnresolvedRef {
        from_node_id: route.id.clone(),
        reference_name: name.clone(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 0,
        file_path: route.file_path.clone(),
        language,
        candidates: Some(vec![name]),
        row_id: None,
        name_tail: None,
    }
}

/// The file's basename (either separator), with `extension` taken off when it ends with it (page-component.ts:18-21).
fn page_component_name(file_path: &str, extension: &str) -> String {
    let base = file_path.rsplit(['/', '\\']).next().unwrap_or(file_path);
    base.strip_suffix(extension).unwrap_or(base).to_string()
}
