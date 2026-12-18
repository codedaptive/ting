use std::path::{Path, PathBuf};

pub(crate) fn start_layer_catch_ups(
    root: &Path,
    bases: &[PathBuf],
    is_stale: impl Fn(&Path) -> bool,
    start: impl FnMut(&Path),
) {
    let Some((_, overlays)) = bases.split_last() else {
        return;
    };
    overlays
        .iter()
        .rev()
        .map(PathBuf::as_path)
        .chain(std::iter::once(root))
        .filter(|layer| is_stale(layer))
        .for_each(start);
}
