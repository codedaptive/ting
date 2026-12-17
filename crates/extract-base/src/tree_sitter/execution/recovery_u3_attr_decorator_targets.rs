// codechi:test rit
//! Test-only decorator targets on native grammars (recovery U3): which annotation node kinds count, how the target
//! is found inside one, and how its name is normalized. Pin: f2b04c92 src/extraction/tree-sitter.ts
//! extractDecoratorsFor 7103-7148 (consider) and 7153-7164 (direct children and `modifiers`).

use super::native_fixture::Native;
use super::observe::extract_checked;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;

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

// Pinned (extractDecoratorsFor 7103-7109 and 7153-7164): only `modifiers` is descended. A C# `attribute_list` is a
// direct child that is not an accepted kind, so its `attribute` is never reached and the method decorates nothing.
#[test]
fn recovery_u3_csharp_attribute_list_is_not_descended_and_decorates_nothing() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        ..Native::new("csharp", Language::Csharp)
    };
    let result = extract_checked("src/C.cs", "class C {\n  [MyAttr]\n  void M() {}\n}", &native);
    assert_eq!(decorates_in(&result, "M"), Vec::<(&str, u32, u32)>::new());
}

// Pinned (extractDecoratorsFor 7103-7141 and 7160-7164): Java annotations sit in `modifiers`; a marker annotation
// names its identifier and an annotation with arguments names the last segment of its scoped identifier, each at
// the annotation's start.
#[test]
fn guard_recovery_u3_java_marker_and_qualified_annotations_decorate_by_last_segment() {
    let native = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        ..Native::new("java", Language::Java)
    };
    let source = "class C {\n  @Override\n  @org.junit.Test(timeout = 5)\n  public void m() {}\n}";
    let result = extract_checked("src/C.java", source, &native);
    assert_eq!(decorates_in(&result, "m"), [("Override", 2, 2), ("Test", 3, 2)]);
}

// Pinned (extractDecoratorsFor 7122-7129 and 7134): a Kotlin annotation whose child is a `user_type` names it; one
// written as a `constructor_invocation` has no accepted target child and emits nothing.
#[test]
fn guard_recovery_u3_kotlin_user_type_annotation_decorates_and_an_invoked_one_does_not() {
    let native = Native {
        functions: &["function_declaration"],
        ..Native::new("kotlin", Language::Kotlin)
    };
    let result = extract_checked("src/f.kt", "@Inject\n@Named(\"x\")\nfun f() {}\n", &native);
    assert_eq!(decorates_in(&result, "f"), [("Inject", 1, 0)]);
}

// Pinned (extractDecoratorsFor 7106-7108, 7128 and 7137): Swift `attribute` nodes in `modifiers` name their
// `user_type`, generic arguments cut at the first `<`.
#[test]
fn guard_recovery_u3_swift_attributes_name_their_user_type_without_generic_arguments() {
    let native = Native {
        functions: &["function_declaration"],
        ..Native::new("swift", Language::Swift)
    };
    let result = extract_checked("src/f.swift", "@objc\n@Argument<Int>\nfunc f() {}\n", &native);
    assert_eq!(decorates_in(&result, "f"), [("objc", 1, 0), ("Argument", 2, 0)]);
}

// Pinned (extractDecoratorsFor 7114-7134): the accepted target kinds are JS/TS-shaped. A Python decorator that is a
// `call` or an `attribute` has no accepted child, so only the bare identifier decorator is emitted.
#[test]
fn guard_recovery_u3_python_only_bare_identifier_decorators_decorate() {
    let native = Native {
        functions: &["function_definition"],
        ..Native::new("python", Language::Python)
    };
    let source = "@staticmethod\n@app.route(\"/\")\n@functools.cache\ndef f():\n    pass\n";
    let result = extract_checked("src/f.py", source, &native);
    assert_eq!(decorates_in(&result, "f"), [("staticmethod", 1, 0)]);
}
