// codechi:test zut
use super::same_folder::same_folder as matches;

#[test]
fn same_folder() {
    for (left, right, expected) in [
        (r"\\?\C:\repo", r"C:\repo", true),
        (r"C:\repo", r"\\?\C:\repo", true),
        (r"\\?\UNC\server\share\repo", r"\\server\share\repo", true),
        (r"C:\repo", r"C:\repo", true),
        (r"C:\repo", r"C:\other", false),
        (r"\\?\C:\repo", r"\\?\C:\other", false),
    ] {
        assert_eq!(matches(left, right), expected, "{left:?} vs {right:?}");
    }
}
