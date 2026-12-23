use crate::Layer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderLineage {
    Flat,
    Unborn,
    Layers(Vec<Layer>),
}
