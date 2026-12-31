// codechi:test zut
use super::leaves_statement_open;

#[test]
fn open_code_before_a_conditional() {
    for last in ["lexer() noexcept", "template <class T>", "f(a,", "x ="] {
        assert!(leaves_statement_open(last.as_bytes()), "{last}");
    }
}

#[test]
fn ended_statements_labels_access_and_statement_macros() {
    for last in ["int a;", "{", "}", "/* c */", "label:", "public:", "private :", "RAPIDJSON_DIAG_OFF(padded)", "FMT_BEGIN"] {
        assert!(!leaves_statement_open(last.as_bytes()), "{last}");
    }
}
