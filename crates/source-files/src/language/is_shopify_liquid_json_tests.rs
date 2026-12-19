// codechi:test zut
use std::fs;

use super::is_shopify_liquid_json;

#[test]
#[ignore = "real temp dir"]
fn is_a_templates_or_sections_json_inside_a_theme() {
    let root = std::env::temp_dir().join(format!("tessera-shopify-json-{}", std::process::id()));
    fs::create_dir_all(root.join("shop/layout")).unwrap();
    fs::write(root.join("shop/layout/theme.liquid"), "").unwrap();
    assert!(is_shopify_liquid_json("shop/templates/product.json", Some(&root)));
    assert!(is_shopify_liquid_json("shop/templates/customers/login.json", Some(&root)));
    assert!(is_shopify_liquid_json("shop/Sections/header-group.JSON", Some(&root)));
    // A .NET project template's JSON is not a theme's.
    assert!(!is_shopify_liquid_json("dotnet/templates/web/.template.config/template.json", Some(&root)));
    assert!(!is_shopify_liquid_json("shop/config/settings_data.json", Some(&root)));
    assert!(!is_shopify_liquid_json("shop/templates/product.json", None));
    fs::remove_dir_all(&root).unwrap();
}
