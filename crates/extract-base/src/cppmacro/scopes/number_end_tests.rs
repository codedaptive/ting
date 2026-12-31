// codechi:test zut
use super::number_end;

#[test]
fn reads_separators_exponents_and_suffixes() {
    assert_eq!(number_end(b"1'000'000;", 0), 9);
    assert_eq!(number_end(b"1.5e+10f)", 0), 8);
    assert_eq!(number_end(b"0x1p-3 ", 0), 6);
    assert_eq!(number_end(b".5}", 0), 2);
    // A quote not before an identifier unit ends the number: a character literal follows.
    assert_eq!(number_end(b"1'}'", 0), 1);
    assert_eq!(number_end(b"1-2", 0), 1);
}
