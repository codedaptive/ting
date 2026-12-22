use std::path::Path;

use crate::DiskFileSource;

pub fn is_shopify_liquid_json(file_path: &str, root_dir: Option<&Path>) -> bool {
    super::is_shopify_liquid_json_with(&DiskFileSource, file_path, root_dir)
}
