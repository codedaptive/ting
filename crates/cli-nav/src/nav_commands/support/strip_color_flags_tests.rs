// codechi:test zut
use super::strip_color_flags;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_lone_color_flag_leaves_no_command() {
    assert_eq!(strip_color_flags(args(&["--no-color"])), args(&[]));
    assert_eq!(strip_color_flags(args(&["--color"])), args(&[]));
    assert_eq!(strip_color_flags(args(&[])), args(&[]));
}

#[test]
fn every_exact_color_token_goes_in_any_position_and_the_rest_keep_their_order() {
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
}

#[test]
fn only_the_exact_tokens_are_removed() {
    let kept = args(&["--colors", "--no-colour", "--color=always", "-color", "--COLOR", "color", "--no-color=1"]);
    assert_eq!(strip_color_flags(kept.clone()), kept);
}
