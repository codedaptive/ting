// codechi:test zit
//! `CandidateFilters::admits`.

use super::candidate_filters::CandidateFilters;
use ::shared::Language;
use ::shared::NodeKind;
use crate::search::query::FieldFilters;

#[test]
fn empty_filters_admit_everything() {
    let all = CandidateFilters::default();
    assert!(all.admits(NodeKind::File, Language::Cobol, "", ""));
}

#[test]
fn kinds_languages_and_field_filters_all_have_to_pass() {
    let filters = CandidateFilters {
        kinds: vec![NodeKind::Function, NodeKind::Method],
        unknown_kind: false,
        languages: vec![Language::Rust],
        fields: Some(FieldFilters {
            paths: vec!["src/".into()],
            names: vec!["user".into()],
        }),
    };
    assert!(filters.admits(NodeKind::Method, Language::Rust, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Class, Language::Rust, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Go, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Rust, "getItem", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Rust, "getUser", "lib/a.rs"));
}

#[test]
fn raw_kind_default_does_not_exclude_known_kinds() {
    let filters = CandidateFilters::default();
    assert!(!filters.unknown_kind);
    assert!(filters.admits(NodeKind::Function, Language::Rust, "f", "src/a.rs"));
    assert!(filters.admits(NodeKind::Class, Language::Rust, "C", "src/a.rs"));
}

#[test]
fn raw_kind_unknown_alone_admits_no_kind() {
    let filters = CandidateFilters { unknown_kind: true, ..CandidateFilters::default() };
    assert!(!filters.admits(NodeKind::Function, Language::Rust, "f", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Class, Language::Rust, "C", "src/a.rs"));
}

#[test]
fn raw_kind_unknown_union_keeps_only_listed_kinds() {
    let filters = CandidateFilters {
        kinds: vec![NodeKind::Function],
        unknown_kind: true,
        ..CandidateFilters::default()
    };
    assert!(filters.admits(NodeKind::Function, Language::Rust, "f", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Class, Language::Rust, "C", "src/a.rs"));
}

#[test]
fn raw_kind_false_with_listed_kind_still_filters() {
    let filters = CandidateFilters {
        kinds: vec![NodeKind::Function],
        unknown_kind: false,
        ..CandidateFilters::default()
    };
    assert!(filters.admits(NodeKind::Function, Language::Rust, "f", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Class, Language::Rust, "C", "src/a.rs"));
}
