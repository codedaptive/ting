use std::path::Path;

use super::{layer_finished, read_layer_currency_in};
use ::index::overlay::OverlayCurrency;

pub(super) fn layer_settled(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    layer_finished(state_dir, root, folder)
        && matches!(
            read_layer_currency_in(state_dir, root, folder),
            Ok(Some(OverlayCurrency::Current | OverlayCurrency::Stale))
        )
}
