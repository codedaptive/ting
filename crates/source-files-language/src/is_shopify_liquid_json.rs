//! `is_shopify_liquid_json`: a Shopify OS 2.0 JSON template or section group.

use std::path::Path;

use super::shopify_theme_root;

/// The theme folders that hold section references.
const TEMPLATE_FOLDERS: [&str; 2] = ["templates", "sections"];

/// The fork's `isShopifyLiquidJson`: `templates/*.json` and `sections/*.json` (at any depth, any case) reference
/// sections by `"type"`, so the Liquid extractor links them, but only inside a Shopify theme. Plenty of other projects
/// keep JSON in folders with those names (a .NET project template, schematics, CMS content), so the directory
/// holding that folder must also hold a theme marker, looked for under `root_dir`, the project root `file_path` is
/// relative to. Without a root there is no theme to find.
pub fn is_shopify_liquid_json(file_path: &str, root_dir: Option<&Path>) -> bool {
    let Some(root_dir) = root_dir else {
        return false;
    };
    if !is_template_json(file_path) {
        return false;
    }
    let exists = |relative: &str| root_dir.join(relative).exists();
    shopify_theme_root(file_path, exists, Some(&TEMPLATE_FOLDERS)).is_some()
}

/// The fork's `/(^|\/)(templates|sections)\/.+\.json$/i`: a `.json` path with a `templates` or `sections` segment
/// before at least one more character. Its `.` does not cross a newline, so neither does the tail here.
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
