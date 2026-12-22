use std::path::Path;

use super::shopify_theme_root;
use crate::file_access::path_exists;
use ::shared::FileSource;

const TEMPLATE_FOLDERS: [&str; 2] = ["templates", "sections"];

pub fn is_shopify_liquid_json_with(files: &dyn FileSource, file_path: &str, root_dir: Option<&Path>) -> bool {
    let Some(root_dir) = root_dir else {
        return false;
    };
    if !is_template_json(file_path) {
        return false;
    }
    let exists = |relative: &str| path_exists(files, &root_dir.join(relative));
    shopify_theme_root(file_path, exists, Some(&TEMPLATE_FOLDERS)).is_some()
}

fn is_template_json(file_path: &str) -> bool {
    if !file_path.to_lowercase().ends_with(".json") {
        return false;
    }
    let segments: Vec<&str> = file_path.split('/').collect();
    segments.iter().enumerate().any(|(i, segment)| {
        let tail = segments[i + 1..].join("/");
        TEMPLATE_FOLDERS.iter().any(|folder| folder.eq_ignore_ascii_case(segment))
            && tail.len() > ".json".len()
            && !tail.contains('\n')
    })
}
