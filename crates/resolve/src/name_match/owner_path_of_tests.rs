// codechi:test rit
//! The owner path of a declaration and its match against a written supertype qualifier (fork
//! `f2b04c92:src/resolution/name-matcher.ts` 29368–29396). Package clauses and qualified owners form the path,
//! with repeated package owners dropped; exactly one matching candidate answers at 0.8, `qualified-name`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The caller, `class Same extends cats.Same {}`: the qualified name is written at column 19.
const BASE_CATS: &str = "class Same extends cats.Same {}\n";

fn declared(file: &str, qualified: &str) -> Node {
    node(
        &format!("class:{file}:Same:3"),
        NodeKind::Class,
        "Same",
        qualified,
        file,
        Language::Scala,
        3,
    )
}

fn caller() -> Node {
    node(
        "class:a/Base.scala:Same:1",
        NodeKind::Class,
        "Same",
        "Same",
        "a/Base.scala",
        Language::Scala,
        1,
    )
}

fn extends_at(from: &str, file: &str, column: u32) -> UnresolvedRef {
    let mut r = uref(
        from,
        "Same",
        EdgeKind::Extends.into(),
        file,
        Language::Scala,
        1,
    );
    r.column = column;
    r
}

fn ask(r: &UnresolvedRef, files: &[(&str, &str)], nodes: Vec<Node>) -> Option<ResolvedRef> {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_file(path, content);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    match_reference(r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
}

#[test]
fn part_b_a_written_package_qualifier_selects_the_package_it_names() {
    let cats = declared("cats/Same.scala", "Same");
    let dogs = declared("dogs/Same.scala", "Same");
    let expected = cats.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", BASE_CATS),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
            ("dogs/Same.scala", "package dogs\n\nclass Same {}\n"),
        ],
        vec![caller(), cats, dogs],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_a_written_qualifier_matches_the_suffix_of_a_longer_package() {
    let cats = declared("org/cats/Same.scala", "Same");
    let dogs = declared("dogs/Same.scala", "Same");
    let expected = cats.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", BASE_CATS),
            ("org/cats/Same.scala", "package org.cats\n\nclass Same {}\n"),
            ("dogs/Same.scala", "package dogs\n\nclass Same {}\n"),
        ],
        vec![caller(), cats, dogs],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_a_written_full_qualifier_must_equal_the_package_path() {
    let org_cats = declared("org/cats/Same.scala", "Same");
    let cats = declared("cats/Same.scala", "Same");
    let expected = org_cats.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "class Same extends org.cats.Same {}\n"),
            ("org/cats/Same.scala", "package org.cats\n\nclass Same {}\n"),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
        ],
        vec![caller(), org_cats, cats],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_a_mismatched_qualifier_gives_no_answer() {
    let cats = declared("cats/Same.scala", "Same");
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "class Same extends dogs.Same {}\n"),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
        ],
        vec![caller(), cats],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

#[test]
fn part_b_every_package_clause_of_the_file_joins_into_the_owner_path() {
    let org_cats = declared("org/cats/Same.scala", "Same");
    let expected = org_cats.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "class Same extends org.cats.Same {}\n"),
            ("org/cats/Same.scala", "package org\npackage cats\n\nclass Same {}\n"),
        ],
        vec![caller(), org_cats],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_an_owner_below_the_package_joins_after_it() {
    let nested = node(
        "class:cats/Same.scala:Same:3",
        NodeKind::Class,
        "Same",
        "Bifoldable::Same",
        "cats/Same.scala",
        Language::Scala,
        3,
    );
    let expected = nested.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "class Same extends cats.Bifoldable.Same {}\n"),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
        ],
        vec![caller(), nested],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_an_owner_that_repeats_the_package_is_dropped_by_the_pinned_rule() {
    // Pinned: the owners `cats` equal the package `cats`, so both segments are dropped and the owner path is empty.
    let repeated = node(
        "class:cats/Same.scala:Same:3",
        NodeKind::Class,
        "Same",
        "cats::Same",
        "cats/Same.scala",
        Language::Scala,
        3,
    );
    let r = extends_at(&caller().id, "a/Base.scala", 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", BASE_CATS),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
        ],
        vec![caller(), repeated],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

