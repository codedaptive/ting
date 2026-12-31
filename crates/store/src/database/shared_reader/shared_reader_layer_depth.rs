use crate::database::overlay::layer_depth::LayerDepth;
use super::shared_reader::SharedReader;

impl LayerDepth for SharedReader {
    fn layer_depth(&self) -> u32 {
        self.pick().layer_depth()
    }
}
