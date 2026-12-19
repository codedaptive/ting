use std::path::Path;

use super::hold_key::HoldKey;
use crate::registry::{ProjectKind, ProjectLayer};

pub(super) fn layers_to_catch_up(
    base: &HoldKey,
    layers: &[ProjectLayer],
    held: impl Fn(&HoldKey) -> bool,
    failed: impl Fn(&HoldKey) -> bool,
    stale: impl Fn(&HoldKey) -> bool,
    mut queue: impl FnMut(&HoldKey),
) {
    let folder = base.folder.as_deref();
    layers
        .iter()
        .filter(|layer| layer.kind == ProjectKind::Overlay)
        .filter(|layer| HoldKey::of(Path::new(&layer.base), folder).root == base.root)
        .map(|layer| HoldKey::of(Path::new(&layer.root), folder))
        .filter(|key| held(key) && !failed(key) && stale(key))
        .for_each(|key| queue(&key));
}
