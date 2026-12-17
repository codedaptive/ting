// codechi:test zut
use super::rewrite_cpp_access_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&rewrite_cpp_access_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn rewrites_access_macros_to_padded_keywords() {
    assert_eq!(run("  JSON_PRIVATE_UNLESS_TESTED:\r\n"), format!("  private{}:\r\n", " ".repeat(19)));
    assert_eq!(run("Q_SIGNALS: // signals\n"), "public   : // signals\n");
    assert_eq!(run("MY_PROTECTED_X :"), "protected      :");
}

#[test]
fn leaves_other_labels_scopes_and_short_names() {
    for src in ["FOO_BAR:\n", "X_PUBLIC::f();", "  A_PUBLIC: x;", "Q_SLOTSX:", "public:", "case FOO_PUBLIC:"] {
        assert_eq!(run(src), src);
    }
}
