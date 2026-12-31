use std::collections::HashSet;

use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

pub(in crate::database) fn merged_by_edge_key<T>(
    shadow: &ShadowedReads,
    mut base: Vec<T>,
    mut overlay: Vec<T>,
    edge: impl Fn(&mut T) -> &mut Edge,
) -> Vec<T> {
    let mut visible = HashSet::new();
    base.retain_mut(|row| {
        let edge = edge(row);
        if shadow.hides_edge(edge) {
            return false;
        }
        if shadow.layer_by_base.contains_key(&edge.target) {
            *edge = shadow.shown_edge(edge.clone());
        }
        visible.insert(EdgeKey::from(&*edge));
        true
    });
    overlay.retain_mut(|row| !visible.contains(&EdgeKey::from(&*edge(row))));
    base.extend(overlay);
    base
}
