// codechi:test zit
use super::{test_support::*, MetadataHooks};
use ::shared::NodeKind;
use ::shared::Visibility;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Metadata;
impl MetadataHooks for Metadata {
    fn signature(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("fn signature()".into())
    }
    fn visibility(&self, _node: Node) -> Option<Visibility> {
        Some(Visibility::Public)
    }
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(true)
    }
    fn is_async(&self, _node: Node) -> Option<bool> {
        Some(false)
    }
    fn is_static(&self, _node: Node) -> Option<bool> {
        Some(true)
    }
    fn is_abstract(&self, _node: Node) -> bool {
        true
    }
    fn return_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("Result".into())
    }
    fn decorators(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        Some(vec!["annotation".into()])
    }
    fn modifiers(&self, _node: Node) -> Vec<String> {
        vec!["modifier".into()]
    }
    fn type_parameters(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        Some(vec!["T".into()])
    }
}
#[test]
fn hooks_preserve_explicit_false_and_merge_modifiers_without_overwriting_decorators() {
    let result = run(
        "trait S { fn method() {} } fn free() {}",
        &Config {
            classes: &["trait_item"],
            methods: &["function_item"],
            metadata: Box::new(Metadata),
            ..Default::default()
        },
    );
    let method = named(&result, "method");
    assert_eq!(method.kind, NodeKind::Method);
    assert_eq!(
        (
            method.visibility,
            method.is_async,
            method.is_static,
            method.is_abstract
        ),
        (
            Some(Visibility::Public),
            Some(false),
            Some(true),
            Some(true)
        )
    );
    assert!(method.is_exported.is_none());
    assert_eq!(method.signature.as_deref(), Some("fn signature()"));
    assert_eq!(method.return_type.as_deref(), Some("Result"));
    assert_eq!(
        method.decorators.as_deref(),
        Some(["annotation".to_string(), "modifier".to_string()].as_slice())
    );
    assert_eq!(
        method.type_parameters.as_deref(),
        Some(["T".to_string()].as_slice())
    );
    assert_eq!(named(&result, "free").is_exported, Some(true));
    assert!(named(&result, "free").is_abstract.is_none());
}

struct OverlappingModifiers;
impl MetadataHooks for OverlappingModifiers {
    fn decorators(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        Some(vec!["same".into()])
    }
    fn modifiers(&self, _node: Node) -> Vec<String> {
        vec!["same".into(), "repeat".into(), "repeat".into()]
    }
}
#[test]
fn repeated_and_overlapping_modifiers_append_after_decorators_without_dedup() {
    let result = run(
        "fn f() {}",
        &Config {
            metadata: Box::new(OverlappingModifiers),
            ..Default::default()
        },
    );
    let expected: Vec<String> = ["same", "same", "repeat", "repeat"]
        .map(String::from)
        .into();
    assert_eq!(named(&result, "f").decorators.as_ref(), Some(&expected));
}

// Fork 4fdda779 tree-sitter.ts:2934-2946: extractInterface omits visibility regardless of interfaceKind.
// A class path classified as a trait still uses extractClass's visibility hook (2742-2765).
#[test]
fn interface_traits_omit_visibility_while_class_traits_keep_it() {
    for (interfaces, classes, expected) in [
        (&["trait_item"][..], &[][..], None),
        (&[][..], &["trait_item"][..], Some(Visibility::Public)),
    ] {
        let config = Config {
            interfaces,
            classes,
            options: || super::WalkerOptions {
                interface_kind: Some(NodeKind::Trait),
                ..Default::default()
            },
            metadata: Box::new(Metadata),
            ..Default::default()
        };
        with_context("pub trait Shape {}", &config, |ctx, root| {
            let extra = super::symbol_metadata(root.named_child(0).unwrap(), NodeKind::Trait, ctx);
            assert_eq!(extra.visibility, expected);
        });
    }
}
