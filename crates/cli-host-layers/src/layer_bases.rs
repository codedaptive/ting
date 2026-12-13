//! `layer_bases`: the registered base stack under a root.

use ::builder::registry::ProjectLayer;
use index_data::ProjectKind;
use std::path::{Path, PathBuf};

/// The most bases a stack is followed through. Registration refuses a base whose chain leads back to the root
/// (`register_project_over`), so a registered stack never loops; the cap only stops a layer record written by
/// hand into a cycle from looping the opener.
const MAX_BASES: usize = 8;

/// The base stack of `root`, top first, as `layer_of` reads each layer record (server spec rule 11: a base can
/// have a base of its own): while the layer at hand is an overlay, its base is pushed and read in turn; a root
/// with no record, or an index of its own, ends the stack. Empty for a plain index; at most `MAX_BASES` entries.
pub fn layer_bases(root: &Path, layer_of: impl Fn(&Path) -> Option<ProjectLayer>) -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    while bases.len() < MAX_BASES {
        let at = bases.last().map_or(root, PathBuf::as_path);
        match layer_of(at) {
            Some(layer) if layer.kind == ProjectKind::Overlay => bases.push(PathBuf::from(layer.base)),
            _ => break,
        }
    }
    bases
}
