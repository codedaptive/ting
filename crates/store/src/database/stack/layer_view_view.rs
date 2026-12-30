use super::LayerView;
use crate::registry::View;

impl LayerView {
    pub fn view(&self) -> &View {
        &self.view
    }
}
