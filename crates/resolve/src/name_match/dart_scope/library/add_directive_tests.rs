// codechi:test zit
//! Fork `dart-libraries.ts:251-309`: `addDirective`.

use std::collections::BTreeSet;

use super::add_directive::add_directive;
use super::dart_directives::DartDirectives;
use super::dart_part_of::DartPartOf;
use super::directive_token::DirectiveToken;
use super::directive_token::DirectiveToken::{Condition, Punctuation, Str, Word};
use super::name_filter::NameFilter;

fn word(w: &str) -> DirectiveToken {
    Word(w.to_owned())
}

#[test]
fn dart_library_takes_a_dotted_name() {
    let mut out = DartDirectives::default();
    assert!(add_directive(&mut out, "library", &[word("app"), Punctuation('.'), word("named")]));
    assert_eq!(out.library_name.as_deref(), Some("app.named"));
}

#[test]
fn dart_part_of_takes_a_uri_or_a_name() {
    let mut by_uri = DartDirectives::default();
    assert!(add_directive(&mut by_uri, "part", &[word("of"), Str("main.dart".into())]));
    assert_eq!(by_uri.part_of, Some(DartPartOf::Uri("main.dart".into())));
    let mut by_name = DartDirectives::default();
    assert!(add_directive(&mut by_name, "part", &[word("of"), word("app")]));
    assert_eq!(by_name.part_of, Some(DartPartOf::Name("app".into())));
    assert!(!add_directive(&mut DartDirectives::default(), "part", &[word("of")]));
}

#[test]
fn dart_import_joins_literals_and_reads_its_clauses() {
    let mut out = DartDirectives::default();
    let tokens = [
        Str("package:a/".into()),
        Str("b.dart".into()),
        word("if"),
        Condition,
        Str("io.dart".into()),
        word("as"),
        word("p"),
        word("show"),
        word("x"),
        Punctuation(','),
        word("y"),
        word("hide"),
        word("y"),
    ];
    assert!(add_directive(&mut out, "import", &tokens));
    let import = &out.imports[0];
    assert_eq!(import.uris, vec!["package:a/b.dart".to_owned(), "io.dart".to_owned()]);
    assert_eq!(import.prefix.as_deref(), Some("p"));
    let shown: BTreeSet<String> = ["x".to_owned(), "y".to_owned()].into();
    let hidden: BTreeSet<String> = ["y".to_owned()].into();
    assert_eq!(import.filter, NameFilter::new(Some(shown), Some(hidden)));
    assert!(!import.filter.lets("y"));
}

#[test]
fn dart_export_without_a_uri_is_no_directive() {
    assert!(!add_directive(&mut DartDirectives::default(), "export", &[word("x")]));
}
