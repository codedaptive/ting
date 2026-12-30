use super::{open_named, StackOpen};
use crate::database::{Store, StoreError};
use crate::location::{graph_file_path, IdentityName};
use crate::registry::Registry;

pub(in crate::database) fn open_graph_layer(
    registry: &Registry,
    identity: &str,
    how: StackOpen,
    overlay: bool,
) -> Result<Store, StoreError> {
    let path = graph_file_path(registry.state_dir(), identity);
    open_named(&path, Some(&IdentityName::Graph(identity.into())), how, overlay)
}
