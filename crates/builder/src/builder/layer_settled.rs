use std::path::Path;

use super::own_layer_fresh::own_layer_fresh;
use super::service_shared::ServiceShared;
use super::{layer_finished, read_layer_currency_in};
use crate::registry::own_layer_folder;
use ::index::overlay::OverlayCurrency;

pub(super) fn layer_settled(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> bool {
    let vcs = ::shared::git::default_vcs();
    if own_layer_folder(&vcs, root) {
        return own_layer_fresh(shared, &vcs, root, folder);
    }
    let state_dir = &shared.options.state_dir;
    layer_finished(state_dir, root, folder)
        && matches!(
            read_layer_currency_in(state_dir, root, folder),
            Ok(Some(OverlayCurrency::Current | OverlayCurrency::Stale))
        )
}
