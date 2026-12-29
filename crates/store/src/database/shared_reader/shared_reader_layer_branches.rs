use super::shared_reader::SharedReader;
use crate::database::overlay::layer_branches::LayerBranches;

impl LayerBranches for SharedReader {
    fn set_layer_branches(&self, branches: &[String]) {
        for handle in &self.handles {
            handle.set_layer_branches(branches);
        }
    }
}
