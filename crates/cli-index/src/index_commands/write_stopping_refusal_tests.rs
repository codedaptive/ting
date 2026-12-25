// codechi:test zut
use super::write_stopping_refusal::write_stopping_refusal;

#[test]
fn zut_only_the_stopping_answer_gets_the_nothing_removed_line() {
    let g = ::cli_support::ASCII_GLYPHS;
    let rows = [
        ("stopping", "the index builder is stopping", true, format!("{} The index builder is stopping; nothing was removed. Run uninit again.\n", g.err)),
        ("other failure", "could not remove the index of /r: denied; not removed: ccting.db", false, String::new()),
        ("not running", "the index builder is not running", false, String::new()),
    ];
    for (name, message, refused, expected) in rows {
        let mut err = Vec::new();
        assert_eq!(write_stopping_refusal(message, &g, &mut err).unwrap(), refused, "{name}");
        assert_eq!(String::from_utf8(err).unwrap(), expected, "{name}");
    }
}
