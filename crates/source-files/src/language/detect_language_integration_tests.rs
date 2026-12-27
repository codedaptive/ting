// codechi:test zit
use super::detect_language;
use ::shared::Language;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn reads_a_theme_json_template_as_liquid_only_inside_a_theme() {
        let root = std::env::temp_dir().join(format!("tessera-detect-shopify-{}", std::process::id()));
        std::fs::create_dir_all(root.join("layout")).unwrap();
        std::fs::write(root.join("layout/theme.liquid"), "").unwrap();
        assert_eq!(detect_language("templates/product.json", None, None, Some(&root)), Language::Liquid);
        assert_eq!(detect_language("templates/product.json", None, None, None), Language::Unknown);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
