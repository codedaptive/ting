//! `resolve_cobol_copybook`: a COBOL copybook member linked to the indexed file it names (fork `resolveCobolCopybook`
//! and `resolveViaImport`'s copybook branch, import-resolver.ts:444-445, :521-560, :3246-3262).

use super::js_module_file::file_node_of;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, ReferenceKind};

const CONFIDENCE: f64 = 0.9;

/// `COPY PAUTBPCB.` names a library member, not a path: the compiler searches its copybook libraries, so the member
/// matches an indexed file whose basename without its extension is the member, case-insensitively. Several matches
/// are ranked: a `.cpy` scores 4, a `.cbl`, `.cob` or `.cobol` 2, anything else 0, plus 1 when the file sits in the
/// importing file's directory; the first best in path order wins. `None` when no indexed file with a file node
/// matches.
///
/// The candidates come from the context's stem lookup (`indexed_files_by_stem`), as the fork's per-context stem index
/// gives them; `StoreContext` builds that index once per context when it remembers the indexed files
/// (`MemoBounds::all_files`, on by default). File nodes are looked up only for the candidates.
pub(super) fn resolve_cobol_copybook(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let from_dir = r.file_path.replace('\\', "/");
    let from_dir = dir_of(&from_dir);
    let mut best = None;
    let mut best_score = -1;
    for path in ctx.indexed_files_by_stem(&r.reference_name) {
        let normalized = path.replace('\\', "/");
        let Some(node) = file_node_of(&path, ctx) else {
            continue;
        };
        let score = score(&normalized, from_dir);
        if score > best_score {
            best_score = score;
            best = Some(node);
        }
    }
    best.map(|node| ResolvedRef::new(r, &node.id, CONFIDENCE, ResolvedBy::Import))
}

/// The candidate's rank: its extension (from the path's last `.`, as the fork slices it) and whether it shares the
/// importing file's directory.
fn score(path: &str, from_dir: &str) -> i32 {
    let ext = path.rfind('.').map_or(String::new(), |dot| path[dot..].to_lowercase());
    let by_ext = match ext.as_str() {
        ".cpy" => 4,
        ".cbl" | ".cob" | ".cobol" => 2,
        _ => 0,
    };
    by_ext + i32::from(dir_of(path) == from_dir)
}

/// A COBOL `imports` reference names a copybook member, which resolves to a file or stays unresolved (a
/// compiler-supplied member such as `DFHAID`); it never links to a same-named symbol through the name matcher.
pub fn is_cobol_copybook_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Cobol && r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
}
