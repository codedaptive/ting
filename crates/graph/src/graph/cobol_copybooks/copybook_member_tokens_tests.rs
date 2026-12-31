// codechi:test zut
//! `copybook_member_tokens`: explore-cobol-copybook.test.ts "copybook member tokens (#2342)".

use crate::graph::cobol_copybooks::copybook_member_tokens;

#[test]
fn keeps_cobol_shaped_words_and_skips_plain_lowercase_english() {
    assert_eq!(
        copybook_member_tokens("where is CVACT01Y included from cust-rec and dfh$aid"),
        ["CVACT01Y", "cust-rec", "dfh$aid"]
    );
}

#[test]
fn dedupes_case_insensitively_and_drops_short_or_digit_only_tokens() {
    assert_eq!(
        copybook_member_tokens("SQLCA sqlca IO 0042 Sqlca"),
        ["SQLCA"]
    );
}

#[test]
fn takes_a_one_word_query_as_a_name_whatever_its_case() {
    assert_eq!(copybook_member_tokens("lgpolicy"), ["lgpolicy"]);
    assert!(copybook_member_tokens("the lgpolicy").is_empty());
}

#[test]
fn strips_trailing_hyphens_and_stops_at_sixteen() {
    assert_eq!(copybook_member_tokens("CUST-REC-- X"), ["CUST-REC"]);
    let many: Vec<String> = (0..20).map(|i| format!("MEM{i:02}")).collect();
    assert_eq!(copybook_member_tokens(&many.join(" ")).len(), 16);
}
