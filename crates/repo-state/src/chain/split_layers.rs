use super::FolderLineage;
use crate::Layer;

pub(super) fn split_layers(lineage: &FolderLineage) -> Option<(&[Layer], &Layer, &Layer)> {
    let FolderLineage::Layers(layers) = lineage else {
        return None;
    };
    let [lower @ .., parent, own] = layers.as_slice() else {
        return None;
    };
    Some((lower, parent, own))
}
