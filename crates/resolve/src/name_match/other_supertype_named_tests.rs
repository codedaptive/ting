// codechi:test rit
//! The self-inheritance fallback and reading a written supertype qualifier at its UTF-16 column (fork
//! `f2b04c92:src/resolution/name-matcher.ts` 29368–29387). The fallback excludes the caller, narrows namesakes by code
//! family and declaring file, and prefers traits for implements references; exactly one answers at 0.8, `qualified-name`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

mod integration {
    use super::*;
    use super::super::other_supertype_named::other_supertype_named;

    fn qualified_target(name: &str, source: &str) -> Option<String> {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.scala", source);
        ctx.add_file("cats.scala", "");
        ctx.add_file("dogs.scala", "");
        ctx.add_node(node("cats", NodeKind::Class, name, &format!("cats::{name}"), "cats.scala", Language::Scala, 1));
        ctx.add_node(node("dogs", NodeKind::Class, name, &format!("dogs::{name}"), "dogs.scala", Language::Scala, 1));
        let mut r = uref("caller", name, EdgeKind::Extends.into(), "use.scala", Language::Scala, 1);
        r.column = 0;
        other_supertype_named(&r, &ctx).map(|resolved| resolved.target_node_id)
    }

    #[test]
    fn zit_pin_regex_once_qualifier_escapes_and_tracks_names() {
        assert_eq!(qualified_target("Sa$me", "cats.Sa$me cats.SaXme"), Some("cats".into()));
        assert_eq!(qualified_target("Other", "dogs.Other dogs.OtherX"), Some("dogs".into()));
    }

    #[test]
    fn zit_pin_regex_once_qualifier_uses_ascii_word_boundary() {
        assert_eq!(qualified_target("Same", "cats.Sameé cats.SameX"), Some("cats".into()));
        assert_eq!(qualified_target("Same", "cats.SameX cats.Same"), None);
    }
}

/// `class Same extends Same {}`: the supertype's name is written at column 19.
const BASE: &str = "class Same extends Same {}\n";

fn scala(id: &str, kind: NodeKind, file: &str, line: u32) -> Node {
    node(id, kind, "Same", "Same", file, Language::Scala, line)
}

fn named_by(from: &str, kind: EdgeKind, file: &str, line: u32, column: u32) -> UnresolvedRef {
    let mut r = uref(from, "Same", kind.into(), file, Language::Scala, line);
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
fn part_b_self_inheritance_names_the_other_type_of_that_name() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let other = scala("class:b/Other.scala:Same:1", NodeKind::Class, "b/Other.scala", 1);
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", BASE), ("b/Other.scala", "class Same {}\n")],
        vec![caller, other.clone()],
    );
    assert_eq!(
        got.map(|m| (m.target_node_id, m.resolved_by, m.confidence)),
        Some((other.id, ResolvedBy::QualifiedName, 0.8))
    );
}

#[test]
fn part_b_the_caller_is_left_out_so_a_lone_namesake_gives_no_other_type() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    assert_eq!(ask(&r, &[("a/Base.scala", BASE)], vec![caller]).map(|m| m.target_node_id), None);
}

#[test]
fn part_b_two_other_types_of_that_name_are_ambiguous_and_give_no_answer() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let first = scala("class:b/Other.scala:Same:1", NodeKind::Class, "b/Other.scala", 1);
    let second = scala("class:c/Other.scala:Same:1", NodeKind::Class, "c/Other.scala", 1);
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", BASE),
            ("b/Other.scala", "class Same {}\n"),
            ("c/Other.scala", "class Same {}\n"),
        ],
        vec![caller, first, second],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

#[test]
fn part_b_a_type_of_another_code_family_is_not_a_namesake() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let rust = node(
        "struct:src/lib.rs:Same:1",
        NodeKind::Struct,
        "Same",
        "Same",
        "src/lib.rs",
        Language::Rust,
        1,
    );
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", BASE), ("src/lib.rs", "struct Same;\n")],
        vec![caller, rust],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

#[test]
fn part_b_a_non_supertype_of_that_name_is_not_a_namesake() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let function = scala("function:b/Other.scala:Same:1", NodeKind::Function, "b/Other.scala", 1);
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", BASE), ("b/Other.scala", "def Same() = 1\n")],
        vec![caller, function],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

#[test]
fn part_b_a_namesake_in_the_declaring_file_is_preferred_to_one_in_another_file() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let same_file = scala("class:a/Base.scala:Same:2", NodeKind::Class, "a/Base.scala", 2);
    let other = scala("class:b/Other.scala:Same:1", NodeKind::Class, "b/Other.scala", 1);
    let expected = same_file.id.clone();
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "class Same extends Same {}\nclass Same {}\n"),
            ("b/Other.scala", "class Same {}\n"),
        ],
        vec![caller, same_file, other],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}

#[test]
fn part_b_for_implements_a_trait_beats_a_class_in_the_same_file() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let trait_node = scala("trait:a/Base.scala:Same:2", NodeKind::Trait, "a/Base.scala", 2);
    let class_node = scala("class:a/Base.scala:Same:3", NodeKind::Class, "a/Base.scala", 3);
    let expected = trait_node.id.clone();
    let r = named_by(&caller.id, EdgeKind::Implements, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", "class Same extends Same {}\ntrait Same {}\nclass Same {}\n")],
        vec![caller, trait_node, class_node],
    );
    assert_eq!(
        got.map(|m| (m.target_node_id, m.resolved_by, m.confidence)),
        Some((expected, ResolvedBy::QualifiedName, 0.8))
    );
}

#[test]
fn part_b_for_extends_two_namesakes_in_the_declaring_file_stay_ambiguous() {
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let trait_node = scala("trait:a/Base.scala:Same:2", NodeKind::Trait, "a/Base.scala", 2);
    let class_node = scala("class:a/Base.scala:Same:3", NodeKind::Class, "a/Base.scala", 3);
    let r = named_by(&caller.id, EdgeKind::Extends, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", "class Same extends Same {}\ntrait Same {}\nclass Same {}\n")],
        vec![caller, trait_node, class_node],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

#[test]
fn part_b_for_implements_two_traits_in_the_declaring_file_stay_ambiguous() {
    // name-matcher.ts 29380–29386: the conformance preference narrows the pool; only a unique survivor answers.
    let caller = scala("class:a/Base.scala:Same:1", NodeKind::Class, "a/Base.scala", 1);
    let first = scala("trait:a/Base.scala:Same:2", NodeKind::Trait, "a/Base.scala", 2);
    let second = scala("trait:a/Base.scala:Same:3", NodeKind::Trait, "a/Base.scala", 3);
    let r = named_by(&caller.id, EdgeKind::Implements, "a/Base.scala", 1, 19);
    let got = ask(
        &r,
        &[("a/Base.scala", "class Same extends Same {}\ntrait Same {}\ntrait Same {}\n")],
        vec![caller, first, second],
    );
    assert_eq!(got.map(|m| m.target_node_id), None);
}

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

#[test]
fn part_b_the_qualifier_is_read_at_the_utf16_column_after_a_non_bmp_character() {
    // `\u{1F600}` is two UTF-16 units and four UTF-8 bytes. The reference's name starts at UTF-16 column 25 (after
    // `// 😀 class Same extends `); a byte index would land inside `extends` and read no qualifier.
    let cats = declared("cats/Same.scala", "Same");
    let dogs = declared("dogs/Same.scala", "Same");
    let expected = cats.id.clone();
    let r = extends_at(&caller().id, "a/Base.scala", 25);
    let got = ask(
        &r,
        &[
            ("a/Base.scala", "// \u{1F600} class Same extends cats.Same\n"),
            ("cats/Same.scala", "package cats\n\nclass Same {}\n"),
            ("dogs/Same.scala", "package dogs\n\nclass Same {}\n"),
        ],
        vec![caller(), cats, dogs],
    );
    assert_eq!(got.map(|m| m.target_node_id), Some(expected));
}
