use super::layer_branches::LayerBranches;
use super::layered_store::LayeredStore;

impl LayerBranches for LayeredStore {
    fn set_layer_branches(&self, branches: &[String]) {
        if let Some((own, below)) = branches.split_last() {
            self.overlay.set_layer_branches(std::slice::from_ref(own));
            self.base.set_layer_branches(below);
        }
    }
}
