// codechi:test zut
use super::shopify_theme_root;

#[test]
fn is_the_directory_holding_the_theme_folder_and_a_marker() {
    let exists = |p: &str| p == "themes/dawn/layout/theme.liquid";
    assert_eq!(shopify_theme_root("themes/dawn/templates/product.json", exists, None).as_deref(), Some("themes/dawn"));
    let at_root = |p: &str| p == "config/settings_schema.json";
    assert_eq!(shopify_theme_root("templates/customers/login.json", at_root, None).as_deref(), Some(""));
}

#[test]
fn is_none_without_a_marker() {
    let nothing = |_: &str| false;
    assert_eq!(shopify_theme_root("templates/product.json", nothing, None), None);
}

#[test]
fn tries_the_folder_nearest_the_file_first_and_honours_the_folder_set() {
    let both = |p: &str| p == "a/layout/theme.liquid" || p == "a/sections/b/layout/theme.liquid";
    assert_eq!(shopify_theme_root("a/sections/b/snippets/x.liquid", both, None).as_deref(), Some("a/sections/b"));
    let only_templates: &[&str] = &["templates", "Sections"];
    assert_eq!(shopify_theme_root("a/sections/b/snippets/x.json", both, Some(only_templates)).as_deref(), Some("a"));
}
