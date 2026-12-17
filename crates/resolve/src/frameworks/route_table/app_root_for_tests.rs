// codechi:test zut
use super::app_root_for;

// Fork frameworks/expo-router.ts:588-590.
#[test]
fn zut_conventional_root_source_belongs_to_root_app() {
    assert_eq!(app_root_for("src/routes/login/+page.svelte"), "");
}

// Fork frameworks/expo-router.ts:588-590.
#[test]
fn zut_nested_app_root_ends_before_conventional_source_directory() {
    assert_eq!(app_root_for("apps/web/src/routes/x/+page.svelte"), "apps/web/");
}

// Fork frameworks/expo-router.ts:591-592.
#[test]
fn zut_unconventional_file_belongs_to_its_folder() {
    assert_eq!(app_root_for("custom/views/page.svelte"), "custom/views/");
}
