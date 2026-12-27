// codechi:test zit
use super::is_source_file;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn counts_a_theme_json_template_only_with_a_root_holding_a_theme() {
        let root = std::env::temp_dir().join(format!("tessera-source-shopify-{}", std::process::id()));
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(root.join("config/settings_schema.json"), "[]").unwrap();
        assert!(is_source_file("sections/header-group.json", None, Some(&root)));
        assert!(!is_source_file("sections/header-group.json", None, None));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
