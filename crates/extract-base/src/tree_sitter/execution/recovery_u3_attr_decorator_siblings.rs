// codechi:test rit
//! Test-only preceding-sibling decorator scan (recovery U3): the scan starts at the declaration or its wrapper,
//! walks backward, steps over configured kinds and stops at the first non-decorator. Pin: f2b04c92
//! src/extraction/tree-sitter.ts extractDecoratorsFor 7184-7208, with consider 7103-7148.

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

/// The `decorates` refs from every node named `owner`, in emission order, with line and column.
fn decorates_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32, u32)> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            ids.contains(&r.from_node_id.as_str())
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Decorates)
        })
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

// Pinned (extractDecoratorsFor 7197-7206, 7117-7120 and 7139): in a TS class body the decorators are siblings
// before each method. The backward walk emits nearest first, takes an invoked member decorator's last segment, and
// stops at the previous method, so `@A` never leaks into `second`. A parenthesized decorator has no accepted target.
#[test]
fn guard_recovery_u3_typescript_member_decorators_walk_back_to_the_previous_member_only() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_definition"],
        ..Native::new("typescript", Language::Typescript)
    };
    let source = "class C {\n  @A\n  first() {}\n  @B\n  @ns.Dec()\n  second() {}\n  @(factory)\n  third() {}\n}";
    let result = extract_checked("src/c.ts", source, &native);
    assert_eq!(decorates_in(&result, "first"), [("A", 2, 2)]);
    assert_eq!(decorates_in(&result, "second"), [("Dec", 5, 2), ("B", 4, 2)]);
    assert_eq!(decorates_in(&result, "third"), Vec::<(&str, u32, u32)>::new());
}

/// Test-only wrapper hook with the pinned Dart rule (languages/dart.ts 617-621): a member that opens a
/// `declaration` is anchored at that declaration.
struct DartDeclarationWrapper;
impl LanguageHooks for DartDeclarationWrapper {
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        let parent = node.parent()?;
        (parent.kind() == "declaration" && parent.named_child(0) == Some(node)).then_some(parent)
    }
}

fn dart_step_over() -> WalkerOptions {
    WalkerOptions {
        decorator_step_over: &["comment", "documentation_comment"],
        ..Default::default()
    }
}

// Pinned (extractDecoratorsFor 7184-7206): a bodiless Dart member sits inside a `declaration`, so its annotation is a
// sibling of the wrapper, not of the signature. With the wrapper hook the scan starts there and steps over the
// comment; without it the signature has no preceding sibling and decorates nothing.
#[test]
fn guard_recovery_u3_dart_wrapper_anchor_reaches_the_annotation_before_the_declaration() {
    let source = "abstract class A {\n  @override\n  // note\n  void run();\n}\n";
    let unwrapped = Native {
        classes: &["class_definition"],
        methods: &["function_signature"],
        walker_options: dart_step_over,
        ..Native::new("dart", Language::Dart)
    };
    let plain = extract_checked("lib/a.dart", source, &unwrapped);
    assert_eq!(decorates_in(&plain, "run"), Vec::<(&str, u32, u32)>::new());
    let wrapped = Native {
        classes: &["class_definition"],
        methods: &["function_signature"],
        walker_options: dart_step_over,
        hooks: Box::new(DartDeclarationWrapper),
        ..Native::new("dart", Language::Dart)
    };
    let anchored = extract_checked("lib/a.dart", source, &wrapped);
    assert_eq!(decorates_in(&anchored, "run"), [("override", 2, 2)]);
}
