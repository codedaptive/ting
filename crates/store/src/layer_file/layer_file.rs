use super::LayerFileReads;
use crate::IndexRead;

pub trait LayerFile: IndexRead + LayerFileReads {}

impl<T: IndexRead + LayerFileReads + ?Sized> LayerFile for T {}
