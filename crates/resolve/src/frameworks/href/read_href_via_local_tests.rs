// codechi:test zut
use super::read_href_via_local;

// Fork frameworks/expo-router.ts:481-513.
#[test]
fn zut_const_initializer_ternary_is_followed_to_both_destinations() {
    let lines = ["const href = cond ? '/a' : '/b'", "goto(href)"];
    let href = read_href_via_local(&lines, 2, 0, "goto", 1).unwrap();
    assert_eq!(href.path, "/a");
    assert_eq!(href.alternates.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/b"]);
}

// Fork frameworks/expo-router.ts:493-501.
#[test]
fn zut_reassignment_between_declaration_and_call_prevents_resolution() {
    let lines = ["const href = '/a'", "href = elsewhere", "goto(href)"];
    assert!(read_href_via_local(&lines, 3, 0, "goto", 1).is_none());
}

// Fork frameworks/expo-router.ts:493,500: `href == x` compares, it does not reassign.
#[test]
fn zut_comparison_between_declaration_and_call_is_not_a_reassignment() {
    let lines = ["let href = '/a'", "if (href == x) {}", "goto(href)"];
    assert_eq!(read_href_via_local(&lines, 3, 0, "goto", 1).unwrap().path, "/a");
}

// Fork frameworks/expo-router.ts:503-509: a continuation line joins the initializer.
#[test]
fn zut_initializer_continues_on_following_lines() {
    let lines = ["const href = cond", "  ? '/a'", "  : '/b'", "goto(href)"];
    let href = read_href_via_local(&lines, 4, 0, "goto", 1).unwrap();
    assert_eq!(href.path, "/a");
    assert_eq!(href.alternates.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/b"]);
}

mod integration {
    use super::*;

    #[test]
    fn zit_escaped_dollar_names_and_distinct_names_do_not_cross_talk() {
        let lines = ["const hrefX = '/wrong'; const href$ = '/dollar'", "goto(href$)"];
        assert_eq!(read_href_via_local(&lines, 2, 0, "goto", 1).unwrap().path, "/dollar");
        let lines = ["const otherX = '/wrong'; const other = '/other'", "goto(other)"];
        assert_eq!(read_href_via_local(&lines, 2, 0, "goto", 1).unwrap().path, "/other");
    }
}
