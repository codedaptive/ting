// codechi:test zut
//! The `packages:` block of a pnpm-workspace.yaml.

use super::parse_pnpm_packages::parse_pnpm_packages;

#[test]
fn quoted_and_bare_items_are_read() {
    let yaml = "packages:\n  - 'packages/*'\n  - \"apps/*\"\n  - tools/build\n  - '!**/example'\n";
    assert_eq!(
        parse_pnpm_packages(yaml),
        ["packages/*", "apps/*", "tools/build", "!**/example"]
    );
}

#[test]
fn another_top_level_key_ends_the_block() {
    let yaml = "packages:\n  - a\ncatalog:\n  - b\n  react: 18\n";
    assert_eq!(parse_pnpm_packages(yaml), ["a"]);
}

#[test]
fn windows_line_ends_and_blank_lines_are_fine() {
    assert_eq!(
        parse_pnpm_packages("packages:\r\n\r\n  - a\r\n  - b\r\n"),
        ["a", "b"]
    );
}

#[test]
fn no_packages_key_gives_nothing() {
    assert!(parse_pnpm_packages("catalog:\n  - a\n").is_empty());
    assert!(parse_pnpm_packages("").is_empty());
}
