use super::Engine;
use ::builder::read_layer_currency_in;
use ::index::overlay::OverlayCurrency;
use std::path::Path;

impl Engine {
    pub(crate) fn overlay_updating(&self, root: &Path, folder: Option<&str>) -> bool {
        let (Some(state), Some(_)) = (self.state_dir.as_deref(), &self.builder) else {
            return false;
        };
        !matches!(read_layer_currency_in(state, root, folder), Ok(None | Some(OverlayCurrency::Current)))
    }
}
