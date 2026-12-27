// codechi:test zut
use std::collections::HashMap;

use super::is_counted_source;
use ::shared::Language;

#[test]
fn counts_discovered_files_and_linguist_programming_extensions() {
    let overrides = HashMap::from([(".fixturelang".to_string(), Language::Php)]);
    for (path, map, expected) in [
        ("src/a.rs", None, true),
        ("Cargo.toml", None, false),
        ("README.md", Some(&overrides), false),
        ("views/page.fixturelang", None, false),
        ("views/page.fixturelang", Some(&overrides), true),
        ("src/main.zig", None, true),
        ("data.json", None, false),
        ("notes.txt", None, false),
    ] {
        assert_eq!(is_counted_source(path, map, None), expected, "{path} {map:?}");
    }
}

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn counts_shopify_json_only_with_a_theme_root() {
        let root = std::env::temp_dir().join(format!("tessera-counted-shopify-{}", std::process::id()));
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(root.join("config/settings_schema.json"), "[]").unwrap();
        assert!(is_counted_source("sections/header-group.json", None, Some(&root)));
        assert!(!is_counted_source("sections/header-group.json", None, None));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
