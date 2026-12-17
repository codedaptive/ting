// codechi:test zit
// Fork 4fdda779 languages/dart.ts:417-428: the type in front of a `<…>` selector.
use super::dart_type_arguments_receiver::dart_type_arguments_receiver;
use super::parse_dart::{all_of_kind, parse};
use crate::tree_sitter::WalkSource;

/// Statement forms of a constructor called with type arguments; the grammar parses some of them as a name, a
/// `<…>` selector and the rest of the chain (an arrow body's form is a `constructor_invocation` instead).
pub(super) const TYPED_CONSTRUCTOR_CALLS: &str = "void f(c) {\n  var p = BlocProvider<Cubit>.value(value: c);\n  g(BlocProvider<Cubit>.value(value: c));\n  BlocProvider<Cubit>.value(value: c);\n}\n";

#[test]
fn zut_only_a_type_arguments_selector_names_the_type_in_front() {
    let tree = parse(TYPED_CONSTRUCTOR_CALLS);
    let found: Vec<_> = all_of_kind(tree.root_node(), "selector")
        .into_iter()
        .filter_map(|s| dart_type_arguments_receiver(Some(s), WalkSource::utf8(TYPED_CONSTRUCTOR_CALLS)))
        .collect();
    assert!(!found.is_empty() && found.iter().all(|r| *r == "BlocProvider"), "{found:?} in {}", tree.root_node().to_sexp());
}

#[test]
fn zut_no_selector_is_none() {
    assert_eq!(dart_type_arguments_receiver(None, WalkSource::utf8("")), None);
}
