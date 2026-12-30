use std::path::Path;
use std::sync::PoisonError;

use super::{open_graph_layer, open_named, StackLayer, StackOpen};
use crate::database::index_state::LayerOrigin;
use crate::database::{Store, StoreError};
use crate::identity::OwnGeneration;
use crate::location::{own_generation_file_path, IdentityName};
use crate::registry::Registry;

pub(in crate::database) fn open_stack_layer(
    registry: Option<&Registry>,
    layer: &StackLayer,
    how: StackOpen,
    overlay: bool,
) -> Result<Store, StoreError> {
    match layer {
        StackLayer::Plain(path) => open_named(path, IdentityName::of(path).as_ref(), how, overlay),
        StackLayer::Graph { identity, branch } => {
            let registry = registry.ok_or_else(|| StoreError::NotInRegistry {
                what: format!("graph {identity}"),
            })?;
            let mut store = open_graph_layer(registry, identity, how, overlay)?;
            *store.origin.get_mut().unwrap_or_else(PoisonError::into_inner) =
                Some(LayerOrigin::Graph { branch: branch.clone(), identity: identity.clone() });
            Ok(store)
        }
        StackLayer::Own { key, generation } => {
            let index = Path::new(&key.folder).join(&key.index_folder);
            let name = IdentityName::Own(OwnGeneration {
                folder: key.folder.clone(),
                index_folder: key.index_folder.clone(),
                generation: *generation,
            });
            open_named(&own_generation_file_path(&index, *generation), Some(&name), how, overlay)
        }
    }
}
