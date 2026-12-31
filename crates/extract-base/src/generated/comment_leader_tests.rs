// codechi:test zut
use super::comment_leader::COMMENT_LEADER;

#[test]
fn reads_the_comment_leaders() {
    let leader = COMMENT_LEADER.as_ref().unwrap();
    for line in ["// x", " /** x", " * x", "# x", "-- x", "<!-- x", "% x", "; x", "' x", "! x", "(* x", "{- x", "\"\"\" x", "''' x", "=begin", "<# x", "@REM x", "rem x", "\u{feff}// x"] {
        assert!(leader.is_match(line), "{line}");
    }
    for line in ["const x = 1;", "x // y", "remove()"] {
        assert!(!leader.is_match(line), "{line}");
    }
}
