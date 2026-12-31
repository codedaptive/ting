// codechi:test zut
//! `parse_query`: the fork's `__tests__/search-query-parser.test.ts` (parseQuery), plus the edges the design note
//! pins (unterminated quote, `language:` case, a `name:` value kept verbatim).

use ::shared::Language;
use ::shared::NodeKind;
use crate::search::query::parse_query;

#[test]
fn returns_plain_text_for_a_query_with_no_field_prefixes() {
    let r = parse_query("authenticate user");
    assert_eq!(r.text, "authenticate user");
    assert!(r.kinds.is_empty());
    assert!(r.languages.is_empty());
    assert!(r.path_filters.is_empty());
    assert!(r.name_filters.is_empty());
}

#[test]
fn extracts_kind_filter_and_removes_it_from_text() {
    let r = parse_query("kind:function auth");
    assert_eq!(r.kinds, vec![NodeKind::Function]);
    assert_eq!(r.text, "auth");
}

#[test]
fn extracts_lang_and_language_as_the_same_filter_family() {
    assert_eq!(
        parse_query("lang:typescript foo").languages,
        vec![Language::Typescript]
    );
    assert_eq!(
        parse_query("language:typescript foo").languages,
        vec![Language::Typescript]
    );
    // The language value is lowercased; the kind value is not.
    assert_eq!(
        parse_query("LANG:TypeScript").languages,
        vec![Language::Typescript]
    );
    assert!(parse_query("kind:Function").kinds.is_empty());
}

#[test]
fn handles_multiple_kind_filters_as_an_or_set() {
    let mut kinds = parse_query("kind:function kind:method auth").kinds;
    kinds.sort();
    assert_eq!(kinds, vec![NodeKind::Function, NodeKind::Method]);
}

#[test]
fn extracts_path_and_name_as_substring_filters_kept_verbatim() {
    let r = parse_query("path:src/api name:Handler");
    assert_eq!(r.path_filters, vec!["src/api"]);
    assert_eq!(r.name_filters, vec!["Handler"]);
}

#[test]
fn preserves_quoted_spans_as_a_single_token() {
    let r = parse_query("path:\"my dir/file\" foo");
    assert_eq!(r.path_filters, vec!["my dir/file"]);
    assert_eq!(r.text, "foo");
}

#[test]
fn an_unterminated_quote_swallows_the_rest_of_the_input() {
    let r = parse_query("foo \"bar baz");
    assert_eq!(r.text, "foo \"bar baz");
    let r = parse_query("path:\"a b");
    // One token `path:"a b`; unquote needs both quotes, so the value keeps its opening quote.
    assert_eq!(r.path_filters, vec!["\"a b"]);
}

#[test]
fn passes_url_like_tokens_through_to_text() {
    let r = parse_query("http://example.com");
    assert_eq!(r.text, "http://example.com");
    assert!(r.kinds.is_empty());
}

#[test]
fn passes_empty_value_tokens_through_as_text() {
    let r = parse_query("kind: foo");
    assert!(r.kinds.is_empty());
    assert!(r.text.contains("kind:"));
    // `path:""` unquotes to empty and stays text too.
    assert_eq!(parse_query("path:\"\"").text, "path:\"\"");
}

#[test]
fn passes_unknown_field_prefixes_through_as_text() {
    let r = parse_query("TODO: needs review");
    assert_eq!(r.text, "TODO: needs review");
    assert!(r.kinds.is_empty());
    assert_eq!(parse_query(":leading colon").text, ":leading colon");
}

#[test]
fn rejects_unknown_values_for_kind() {
    let r = parse_query("kind:invalid foo");
    assert!(r.kinds.is_empty());
    assert!(r.text.contains("kind:invalid"));
}

#[test]
fn handles_all_filters_no_text_query() {
    let r = parse_query("kind:function lang:typescript");
    assert_eq!(r.kinds, vec![NodeKind::Function]);
    assert_eq!(r.languages, vec![Language::Typescript]);
    assert_eq!(r.text, "");
}

#[test]
fn survives_empty_input() {
    let r = parse_query("");
    assert_eq!(r.text, "");
    assert!(r.kinds.is_empty());
}

#[test]
fn survives_a_very_long_input() {
    let huge = "foo ".repeat(5000);
    assert!(!parse_query(&huge).text.is_empty());
}

#[test]
fn joins_text_parts_with_one_space() {
    assert_eq!(parse_query("  a \t b\u{3000}kind:class  c ").text, "a b c");
}
