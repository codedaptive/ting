// codechi:test zit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named, WalkerOptions,
};

#[test]
fn comment_filters_work_independently_and_keep_unselected_comment_categories() {
    let source =
        "const n = 1; // trailing\n// banner\n\n// prose\n//go:embed file\nfunction f() {}";
    for (options, expected) in [
        (
            (|| WalkerOptions {
                docstring_skips_trailing_comments: true,
                ..Default::default()
            }) as fn() -> WalkerOptions,
            "banner\nprose\ngo:embed file",
        ),
        (
            (|| WalkerOptions {
                docstring_skips_detached_comments: true,
                ..Default::default()
            }) as fn() -> WalkerOptions,
            "prose\ngo:embed file",
        ),
        (
            (|| WalkerOptions {
                docstring_skips_directives: true,
                ..Default::default()
            }) as fn() -> WalkerOptions,
            "trailing\nbanner\nprose",
        ),
    ] {
        let result = extract_tree_sitter(
            "test.ts",
            source,
            &CallableFixture {
                options,
                ..Default::default()
            },
        );
        assert_eq!(named(&result, "f").docstring.as_deref(), Some(expected));
    }
}

#[test]
fn filtered_scans_climb_wrappers_and_keep_nondirective_near_misses() {
    let result = extract_tree_sitter(
        "test.ts",
        "// line x\n//Line:tool\n//go: tool\n//go:embed file\nexport function f() {}",
        &CallableFixture {
            options: || WalkerOptions {
                docstring_skips_directives: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(
        named(&result, "f").docstring.as_deref(),
        Some("line x\nLine:tool\ngo: tool")
    );
}
