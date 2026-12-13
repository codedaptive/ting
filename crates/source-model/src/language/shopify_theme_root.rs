//! `shopify_theme_root`: the Shopify theme a project file sits in.

/// What marks a theme's root beside its folders: the `layout/theme.liquid` every theme has, or its settings schema.
const SHOPIFY_THEME_MARKERS: [&str; 2] = ["layout/theme.liquid", "config/settings_schema.json"];

/// The folders a Shopify theme is made of.
const SHOPIFY_THEME_FOLDERS: [&str; 8] = [
    "assets",
    "blocks",
    "config",
    "layout",
    "locales",
    "sections",
    "snippets",
    "templates",
];

/// The fork's `shopifyThemeRoot`: the directory holding the theme folder `file_path` sits in (a folder named, in any
/// case, in `folders`, by default every theme folder), when that directory also holds one of the theme markers.
/// Project-relative and `/`-separated, `""` for the project root; `None` when the file is in no theme. `exists`
/// says whether a project-relative path exists. The folder nearest the file is tried first.
pub fn shopify_theme_root(file_path: &str, exists: impl Fn(&str) -> bool, folders: Option<&[&str]>) -> Option<String> {
    let folders = folders.unwrap_or(&SHOPIFY_THEME_FOLDERS);
    let segments: Vec<&str> = file_path.split('/').collect();
    (0..segments.len().saturating_sub(1)).rev().find_map(|i| {
        if !folders.iter().any(|folder| folder.eq_ignore_ascii_case(segments[i])) {
            return None;
        }
        let theme_dir = segments[..i].join("/");
        let has_marker = SHOPIFY_THEME_MARKERS.iter().any(|marker| {
            exists(&if theme_dir.is_empty() {
                marker.to_string()
            } else {
                format!("{theme_dir}/{marker}")
            })
        });
        has_marker.then_some(theme_dir)
    })
}
