use store_bm25::prefix_upper_bound;

#[test]
fn exclusive_unicode_bound() {
    assert_eq!(prefix_upper_bound(""), None);
    assert_eq!(prefix_upper_bound("\u{10ffff}"), None);
    assert_eq!(prefix_upper_bound("abc"), Some("abd".into()));
    assert_eq!(prefix_upper_bound("x\u{10ffff}\u{10ffff}"), Some("y".into()));
    assert_eq!(prefix_upper_bound("\u{d7ff}"), Some("\u{e000}".into()));
}
