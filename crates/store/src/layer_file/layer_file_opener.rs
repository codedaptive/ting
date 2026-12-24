use super::{LayerFile, LayerFileWriter, LayerView};
use crate::StoreError;
use std::path::Path;

pub trait LayerFileOpener {
    fn open_layer_file(&self, path: &Path) -> Result<Box<dyn LayerFile + Send + Sync>, StoreError>;
    fn open_layer_file_writer(
        &self,
        path: &Path,
    ) -> Result<Box<dyn LayerFileWriter + Send + Sync>, StoreError>;
    fn open_layer_view(
        &self,
        top_first: &[&Path],
    ) -> Result<Box<dyn LayerView + Send + Sync>, StoreError>;
}
