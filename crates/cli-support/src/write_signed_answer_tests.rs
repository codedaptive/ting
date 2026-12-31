// codechi:test zut
use super::write_signed_answer::write_signed_answer;
use tool_support::folder::PARTIAL_INDEX_SIGN;

#[test]
fn zut_write_signed_answer() {
    let sign = PARTIAL_INDEX_SIGN;
    let rows: [(&str, bool, bool, String, String); 12] = [
        ("report\n", false, false, "report\n".into(), "".into()),
        ("{\"a\": 1}\n", false, true, "{\"a\": 1}\n".into(), "".into()),
        ("{\"a\": 1}\n", true, true, "{\"a\": 1}\n".into(), format!("{sign}\n")),
        ("Index: i1 write 2\n", true, true, "Index: i1 write 2\n".into(), format!("{sign}\n")),
        ("", true, false, format!("{sign}\n"), "".into()),
        ("report\n", true, false, format!("report\n\n{sign}\n"), "".into()),
        ("report", true, false, format!("report\n\n{sign}\n"), "".into()),
        (
            "body\n\nIndex: abc write 3\n",
            true,
            false,
            format!("body\n\n{sign}\n\nIndex: abc write 3\n"),
            "".into(),
        ),
        (
            "Complete.\nStale: a.rs\nFolder: f1\nIndex: i1 write 2\nIndex: i2 write 0\n",
            true,
            false,
            format!("Complete.\n\n{sign}\n\nStale: a.rs\nFolder: f1\nIndex: i1 write 2\nIndex: i2 write 0\n"),
            "".into(),
        ),
        (
            "Index: no revision write 0\n",
            true,
            false,
            format!("{sign}\n\nIndex: no revision write 0\n"),
            "".into(),
        ),
        (
            "Index: a write 1\nmore\n",
            true,
            false,
            format!("Index: a write 1\nmore\n\n{sign}\n"),
            "".into(),
        ),
        (
            "Index:   complete, built with 1.0",
            true,
            false,
            format!("Index:   complete, built with 1.0\n\n{sign}\n"),
            "".into(),
        ),
    ];
    for (answer, signed, json, want_out, want_err) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        write_signed_answer(answer, signed, json, &mut out, &mut err).unwrap();
        let got = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(got, (want_out, want_err), "answer {answer:?}, signed {signed}, json {json}");
    }
}
