//! The public query grammar and the filters search applies before paging.
use search_query::*;
use shared_model::{Language, NodeKind};

#[test]
fn kinds_keep_order_and_repeats_and_language_aliases_fold_case() {
    let q = parse_query("kind:method lang:Rust find kind:function language:GO kind:method");
    assert_eq!(q.text, "find");
    assert_eq!(
        q.kinds,
        [NodeKind::Method, NodeKind::Function, NodeKind::Method]
    );
    assert_eq!(q.languages, [Language::Rust, Language::Go]);
}

#[test]
fn quoted_values_keep_spaces_and_an_open_quote_consumes_the_rest() {
    let q = parse_query(r#"path:"My Dir" find "a b" name:"x kind:class"#);
    assert_eq!(q.path_filters, ["My Dir"]);
    assert_eq!(q.text, r#"find "a b""#);
    assert_eq!(q.name_filters, ["\"x kind:class"]);
    assert!(q.kinds.is_empty());
}

#[test]
fn unrecognized_or_empty_filters_remain_text() {
    let raw = r#"kind:Function lang:madeup name: path:"" foo:bar http://example.com"#;
    let q = parse_query(raw);
    assert_eq!(q.text, raw);
    assert!(field_filters_of(&q).is_none());
}

#[test]
fn folded_literals_match_any_value_in_each_required_family() {
    let q = parse_query("path:LIB/ path:100% name:Ärger name:get_user");
    assert!(q.text.is_empty());
    let f = field_filters_of(&q).unwrap();
    assert!(passes_field_filters("ÄRGER", "lib/x", &f));
    assert!(passes_field_filters("Get_UserId", "100%", &f));
    assert!(!passes_field_filters("GetXUserId", "lib/x", &f));
    assert!(!passes_field_filters("Ärger", "1000", &f));
    assert!(passes_field_filters(
        "any",
        "lib/x",
        &field_filters_of(&parse_query("path:lib")).unwrap()
    ));
}

#[test]
fn fts_separates_qualifiers_and_strips_operators_and_specials() {
    assert_eq!(
        fts_phrases("stage_apply::run AND \"get'User\"* (x) ^y or Not near NEARx a:b ->"),
        [
            "stage_apply",
            "run",
            "getUser",
            "x",
            "y",
            "NEARx",
            "ab",
            "->"
        ]
    );
    assert!(fts_phrases("** AND").is_empty());
}

#[test]
fn edit_distance_counts_case_sensitive_utf16_edits() {
    for (a, b, d) in [
        ("Abc", "abc", 1),
        ("abc", "ac", 1),
        ("", "😀", 2),
        ("kitten", "sitting", 3),
        ("é", "é", 0),
    ] {
        assert_eq!(bounded_edit_distance(a, b, 4), d);
    }
}

#[test]
fn edit_budget_reports_one_over_for_length_and_substitution_excess() {
    assert_eq!(bounded_edit_distance("ab", "abcdef", 1), 2);
    assert_eq!(bounded_edit_distance("abcd", "wxyz", 1), 2);
}
