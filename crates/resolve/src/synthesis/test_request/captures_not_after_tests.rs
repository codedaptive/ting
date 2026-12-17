// codechi:test zit
//! `captures_not_after`: the fork's `(?<![\w$.])` and `(?<![\w$>:\\])` (4fdda779 tier-synthesizer.ts:924-925, 939).

use regex::Regex;

use super::captures_not_after;

#[test]
fn zut_captures_not_after_refuses_banned_predecessors() {
    let verb = Regex::new(r"(get)\s*\(").unwrap();
    let prefixed = Regex::new(r"(?:Pre\.)?(get)\(").unwrap();
    for (re, source, banned, expected) in [
        (
            &verb,
            "get( xget( .get( $get( >get( _get(",
            &b"$."[..],
            vec![0, 24],
        ),
        (&verb, ">get( :get( \\get( .get(", &b"$>:\\"[..], vec![19]),
        (
            &prefixed,
            "Pre.get( a.Pre.get( Pre.get(",
            &b"."[..],
            vec![0, 20],
        ),
        (&verb, "\u{e9}get(", &b"$."[..], vec![2]),
    ] {
        let starts: Vec<usize> = captures_not_after(re, source, banned)
            .iter()
            .map(|c| c.get_match().start())
            .collect();
        assert_eq!(starts, expected, "{source}");
    }
}
