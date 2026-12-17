// codechi:test zit
//! Recovery U2, options: the WalkerOptions non-AST flags each change the walker's output when set, and leave the default
//! output when unset. Each case binds the native Rust or TypeScript grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::NodeKind;

// Expected: interface_kind names the kind interface declarations take; the default is Interface.
#[test]
fn recovery_u2_interface_kind_option_names_the_kind_of_interface_nodes() {
    let mut configured = Native::new("rust", Language::Rust);
    configured.interfaces = &["trait_item"];
    configured.walker_options = || WalkerOptions {
        interface_kind: Some(NodeKind::Trait),
        ..Default::default()
    };
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "trait T {}", &configured), "T"), [NodeKind::Trait]);
    let mut default = Native::new("rust", Language::Rust);
    default.interfaces = &["trait_item"];
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "trait T {}", &default), "T"), [NodeKind::Interface]);
}

// Expected: an extra class node type is treated as a class; without the option the same node is not minted.
#[test]
fn recovery_u2_extra_class_node_types_option_mints_the_extra_type_as_a_class() {
    let mut configured = Native::new("rust", Language::Rust);
    configured.walker_options = || WalkerOptions {
        extra_class_types: &["mod_item"],
        ..Default::default()
    };
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "mod m {}", &configured), "m"), [NodeKind::Class]);
    let default = Native::new("rust", Language::Rust);
    assert!(kinds_named(&extract_checked("src/test.rs", "mod m {}", &default), "m").is_empty());
}

// Expected: a docstring search steps over an attribute only when the step-over option names it; otherwise the
// attribute ends the search and the comment above it is not the docstring.
#[test]
fn recovery_u2_docstring_step_over_option_passes_over_an_attribute_to_the_comment_above() {
    let source = "/// Doc\n#[inline]\nfn f() {}";
    let mut configured = Native::new("rust", Language::Rust);
    configured.functions = &["function_item"];
    configured.walker_options = || WalkerOptions {
        docstring_step_over: &["attribute_item"],
        ..Default::default()
    };
    let stepped = extract_checked("src/test.rs", source, &configured);
    assert_eq!(node_named(&stepped, "f").and_then(|n| n.docstring.clone()).as_deref(), Some("Doc"));
    let mut default = Native::new("rust", Language::Rust);
    default.functions = &["function_item"];
    let unstepped = extract_checked("src/test.rs", source, &default);
    assert_eq!(node_named(&unstepped, "f").and_then(|n| n.docstring.clone()), None);
}

// Expected: with the detached-comment option on, a comment separated from the declaration by a blank line is not the
// docstring, and the comment directly above it is.
#[test]
fn recovery_u2_docstring_skips_detached_comments_option_drops_the_separated_comment() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    native.walker_options = || WalkerOptions {
        docstring_skips_detached_comments: true,
        ..Default::default()
    };
    let result = extract_checked("src/test.ts", "// detached\n\n// doc\nfunction f() {}", &native);
    assert_eq!(node_named(&result, "f").and_then(|n| n.docstring.clone()).as_deref(), Some("doc"));
}
