//! The folder preference for component names (fork 4fdda779 src/resolution/frameworks/component-folder.ts:1-26): when
//! a name has several definitions, those in the referencing file's folder or below it come first. The folder is
//! compared whole, slash included, so `src/ui/` never holds `src/ui-kit/Widget.astro`.

use ::shared_model::Node;

/// The candidates in `from_file`'s folder or a folder below it, in their given order. A file at the project root has
/// no folder to prefer, so it gets none: its folder `""` would hold every definition and skip the "only an
/// unambiguous name resolves" rule (component-folder.ts:6-10).
pub(crate) fn in_referencing_folder(from_file: &str, candidates: &[Node]) -> Vec<Node> {
    let Some(cut) = from_file.rfind('/') else {
        return Vec::new();
    };
    let folder = &from_file[..=cut];
    candidates
        .iter()
        .filter(|candidate| candidate.file_path.starts_with(folder))
        .cloned()
        .collect()
}
