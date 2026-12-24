use super::{LayerFile, LayerFileWrites};

pub trait LayerFileWriter: LayerFile + LayerFileWrites {}

impl<T: LayerFile + LayerFileWrites + ?Sized> LayerFileWriter for T {}
