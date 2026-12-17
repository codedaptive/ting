// codechi:test rit
use super::strip_quotes;

#[test]
fn zut_one_quote_comes_off_each_end() {
    assert_eq!(strip_quotes("'PROG'"), "PROG");
    assert_eq!(strip_quotes("\"PROG\""), "PROG");
    assert_eq!(strip_quotes("''X''"), "'X'");
    assert_eq!(strip_quotes("'X"), "X");
    assert_eq!(strip_quotes("PROG"), "PROG");
    assert_eq!(strip_quotes("'"), "");
}
