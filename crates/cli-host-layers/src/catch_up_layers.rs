//! `catch_up_layers`: the builder's catch-up of a root's stale overlay layers before each open of a root the table does not hold.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Asks `catch_up` to catch up each stale overlay layer of `root` over its base stack `bases` (top first, as
/// `layer_bases` gives it), so the open reads no mixed revisions (server spec rule 11). The overlay layers
/// are `root` and every base but the last (the bottom of the stack: an index, or where
/// `layer_bases` stopped at its cap); they are visited bottom-most first,
/// since a layer is caught up over the base under it, and only those `is_stale` calls stale are asked.
/// `catch_up(layer, remaining)` answers true only when the layer caught up within `remaining`; the server's
/// `catch_up` asks the builder (`ProjectBuilder::catch_up_layer`), and false covers a builder that cannot help, a timeout, a root
/// it does not hold, another process's lock and a failure. One deadline, `bound` from now, covers the whole call
/// (the call's time bound, as rule 36's catch-up has). The first false, or a spent bound, ends the walk: the
/// caller opens the root anyway, and the read of a layer still behind answers rule 11's guidance while the
/// catch-up goes on.
pub fn catch_up_layers(
    root: &Path,
    bases: &[PathBuf],
    is_stale: impl Fn(&Path) -> bool,
    catch_up: impl Fn(&Path, Duration) -> bool,
    bound: Duration,
) {
    let Some((_bottom, overlay_bases)) = bases.split_last() else {
        return;
    };
    let deadline = Instant::now() + bound;
    let layers = overlay_bases.iter().rev().map(PathBuf::as_path).chain(std::iter::once(root));
    for layer in layers.filter(|layer| is_stale(layer)) {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || !catch_up(layer, remaining) {
            return;
        }
    }
}
