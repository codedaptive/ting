// codechi:test rit
use super::write_partial_index_sign::write_partial_index_sign;
use tool_support::folder::PARTIAL_INDEX_SIGN;

#[test]
fn zut_sign_follows_the_answer_on_its_stream() {
    let sign = PARTIAL_INDEX_SIGN;
    let rows: [(&str, bool, String, String); 6] = [
        ("{\n  \"a\": 1\n}\n", true, "".into(), format!("{sign}\n")),
        ("report, not JSON", true, "".into(), format!("{sign}\n")),
        ("[1, 2]\n", false, format!("\n{sign}\n"), "".into()),
        ("", false, format!("{sign}\n"), "".into()),
        ("report\n", false, format!("\n{sign}\n"), "".into()),
        ("report", false, format!("\n\n{sign}\n"), "".into()),
    ];
    for (answer, json, want_out, want_err) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        write_partial_index_sign(answer, json, &mut out, &mut err).unwrap();
        let got = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(got, (want_out, want_err), "answer {answer:?}, json {json}");
    }
}
