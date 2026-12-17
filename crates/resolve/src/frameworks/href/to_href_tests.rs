// codechi:test zut
use super::to_href;

// Fork frameworks/expo-router.ts:328-334.
#[test]
fn zut_strips_query_and_hash_from_path_but_keeps_display() {
    let href = to_href(Some("/article?sort=1#top")).unwrap();
    assert_eq!(href.path, "/article");
    assert_eq!(href.display, "/article?sort=1#top");
}

// Fork frameworks/expo-router.ts:328-334.
#[test]
fn zut_renders_interpolation_in_display() {
    let href = to_href(Some("/article/\0")).unwrap();
    assert_eq!(href.path, "/article/\0");
    assert_eq!(href.display, "/article/${…}");
}

// Fork frameworks/expo-router.ts:329-332.
#[test]
fn zut_empty_literal_has_no_href() {
    assert!(to_href(Some("")).is_none());
}
