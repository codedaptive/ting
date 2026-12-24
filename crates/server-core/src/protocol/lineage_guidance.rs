use ::shared::LINEAGE_LEVEL_CEILING;
use std::path::Path;

const CEILING_NAME: &str = concat!("shared::", stringify!(LINEAGE_LEVEL_CEILING));

pub fn lineage_guidance(root: &Path, levels: usize) -> String {
    format!(
        "{root} has {levels} lineage levels; Ting serves a folder with at most {ceiling}. \
         Reduce the depth: set the folder's parent nearer the trunk (branch.<branch>.ccvcslibParent), \
         or rebase onto a branch nearer it; or build Ting with a higher {CEILING_NAME}.",
        root = root.display(),
        ceiling = LINEAGE_LEVEL_CEILING,
    )
}
