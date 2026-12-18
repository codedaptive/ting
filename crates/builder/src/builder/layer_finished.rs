use std::path::Path;

use super::read_layer_currency_in::read_layer_currency_in;
use crate::folder::index_folder;
use crate::registry::drop_marker;
use ::index::overlay::OverlayCurrency;
use ::store::location::database_path_in;

pub(super) fn layer_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    matches!(drop_marker(state_dir, root).try_exists(), Ok(false))
        && database_path_in(root, index_folder(folder).as_deref()).is_file()
        && matches!(
            read_layer_currency_in(state_dir, root, folder),
            Ok(Some(OverlayCurrency::Current | OverlayCurrency::Stale))
        )
}
