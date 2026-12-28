use super::{current_generation::current_generation, own_layer_key_in};
use ::store::location::database_path_in;
use ::store::registry::RegistryState;
use std::path::Path;

pub fn status_stamp_of(state: Option<&RegistryState>, root: &Path, folder: Option<&str>) -> Option<String> {
    if let Some(record) = current_generation(state?, &own_layer_key_in(root, folder)) {
        return Some(format!("own:{}:{:?}", record.generation, record.state));
    }
    Some(match ::shared::file_identity(&database_path_in(root, folder)) {
        Some((dev, inode)) => format!("flat:{dev}:{inode}"),
        None => "none".to_string(),
    })
}
