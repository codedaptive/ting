use super::LayerFile;
use crate::IndexRead;

pub trait LayerView: IndexRead {
    fn layers(&self) -> Vec<&dyn LayerFile>;
}
