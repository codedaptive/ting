// codechi:test zut
use super::line_hits::line_hits;
use regex::bytes::Regex;

#[test]
fn zut_line_hits_reports_each_matching_line_as_ripgrep_does() {
    // (label, text, pattern, hits as (line, text, column, cut surrogate))
    let rows: Vec<(&str, &[u8], &str, Vec<(u32, &str, u32, Option<u16>)>)> = vec![
        ("second line", b"a\nb\n", "b", vec![(2, "b", 0, None)]),
        (
            "one hit per line",
            b"needle needle\n",
            "needle",
            vec![(1, "needle needle", 0, None)],
        ),
        ("crlf anchor", b"a\r\n", "a$", vec![]),
        ("crlf text", b"a\r\n", "a", vec![(1, "a", 0, None)]),
        ("empty line", b"x\n\nneedle", "^$", vec![(2, "", 0, None)]),
        (
            "no line after the last newline",
            b"a\n",
            "",
            vec![(1, "a", 0, None)],
        ),
        ("unterminated", b"a", "", vec![(1, "a", 0, None)]),
        ("empty text", b"", "", vec![]),
        ("line feed never matched", b"a\nb\n", r"a\s", vec![]),
        (
            "invalid bytes",
            b"x\xff\xfe needle\n",
            "needle",
            vec![(1, "x\u{fffd}\u{fffd} needle", 4, None)],
        ),
        (
            "astral column",
            "😀needle\n".as_bytes(),
            "needle",
            vec![(1, "😀needle", 2, None)],
        ),
    ];
    let mut failures = Vec::new();
    for (label, text, pattern, expected) in rows {
        let regex = Regex::new(&format!("(?m){pattern}")).unwrap();
        let mut hits = Vec::new();
        line_hits("p", text, &regex, |hit| hits.push(hit));
        let actual: Vec<_> = hits
            .iter()
            .map(|hit| (hit.line, hit.text.as_str(), hit.column, hit.cut_surrogate))
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(line, text, column, surrogate)| (line, text, Some(column), surrogate))
            .collect();
        if actual != expected || hits.iter().any(|hit| hit.path != "p") {
            failures.push(format!("{label}: got {hits:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
