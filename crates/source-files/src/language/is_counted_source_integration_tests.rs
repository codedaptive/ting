// codechi:test zit
use super::is_counted_source;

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
