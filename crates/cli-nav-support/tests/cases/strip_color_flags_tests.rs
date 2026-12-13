use cli_nav_support::strip_color_flags;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn only_exact_color_tokens_are_removed_even_after_the_end_marker() {
    assert_eq!(strip_color_flags(args(&["files", "--color", "-j"])), args(&["files", "-j"]));
    assert_eq!(
        strip_color_flags(args(&["--color", "node", "x", "--no-color", "-f", "a.ts"])),
        args(&["node", "x", "-f", "a.ts"])
    );
    assert_eq!(
        strip_color_flags(args(&["node", "--no-color", "--no-color", "--color"])),
        args(&["node"])
    );
    // The fork filters argv before commander sees it, so a `--` separator does not protect the token.
    assert_eq!(strip_color_flags(args(&["node", "--", "--no-color"])), args(&["node", "--"]));
    let kept = args(&["--colors", "--no-colour", "--color=always", "-color", "--COLOR", "color", "--no-color=1"]);
    assert_eq!(strip_color_flags(kept.clone()), kept);
}
