// codechi:test rit
//! Test-only native controls for the executable-body walker (recovery U3). Each expectation is the pinned result
//! from f2b04c92 src/extraction/tree-sitter.ts visitFunctionBody (7461-7745). The body walker is not the declaration
//! dispatcher: it never asks the language's visitNode hook, and it reaches the bare-call, member-read and Dart type
//! branches at every body node.

use super::native_fixture::Native;
use super::observe::{extract_checked, nodes_named, refs_from};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// References of `kind` emitted from the single node named `owner`, as (name, line, column) in emission order.
fn refs_at<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<(&'a str, u32, u32)> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 1, "{owner} must be extracted exactly once before its references are read");
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

fn text<'a>(node: Node, source: WalkSource<'a>) -> &'a str {
    source.node_text(node)
}

/// C names a function inside its declarator (`f` in `void f(void)`); the fixture reads it there.
struct CDeclaratorName;
impl LanguageHooks for CDeclaratorName {
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let inner = node.child_by_field_name("declarator")?.child_by_field_name("declarator")?;
        Some(text(inner, *source).to_string())
    }
}

// Pinned (visitFunctionBody 7469-7473 delegating to visitNode 1596-1603): a function-like macro defined inside a C
// body is still a macro, a `constant` named by its `name` field with the trimmed directive as its signature, and the
// body's own calls stay with the function.
#[test]
fn recovery_u3_body_c_function_like_macro_is_a_constant() {
    let native = Native {
        functions: &["function_definition"],
        hooks: Box::new(CDeclaratorName),
        ..Native::bound("c", Language::C)
    };
    let result = extract_checked(
        "src/test.c",
        "void f(void) {\n#define SQ(x) ((x) * (x))\n  g();\n}\n",
        &native,
    );
    assert_eq!(
        nodes_named(&result, "SQ"),
        [(NodeKind::Constant, Some("#define SQ(x) ((x) * (x))"))]
    );
    assert_eq!(refs_from(&result, "f", EdgeKind::Calls), ["g"]);
}

/// Mirrors the pinned Ruby visitNode hook's mixin branch (languages/ruby.ts 33-66): a receiverless
/// `include`/`extend`/`prepend` call is consumed and records `implements` for each constant argument.
struct RubyMixinHook;
impl LanguageHooks for RubyMixinHook {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "call" || node.child_by_field_name("receiver").is_some() {
            return false;
        }
        let Some(method) = node.child_by_field_name("method") else {
            return false;
        };
        if !matches!(text(method, ctx.walk_source()), "include" | "extend" | "prepend") {
            return false;
        }
        let Some(args) = node.child_by_field_name("arguments") else {
            return false;
        };
        let mut cursor = args.walk();
        let names: Vec<String> = args
            .named_children(&mut cursor)
            .filter(|a| matches!(a.kind(), "constant" | "scope_resolution"))
            .map(|a| text(a, ctx.walk_source()).to_string())
            .collect();
        for name in names {
            ctx.add_ref(name, EdgeKind::Implements, node);
        }
        true
    }
}

// Pinned (visitFunctionBody 7461-7745: the body walker never calls extractor.visitNode; 7499-7500 extractCall): an
// `include Helpers` written inside a method body is an ordinary call there, so the language's visitNode hook never
// sees it and no `implements` reference is recorded.
#[test]
fn recovery_u3_body_walker_does_not_dispatch_the_visit_node_hook() {
    let native = Native {
        functions: &["method"],
        calls: &["call"],
        hooks: Box::new(RubyMixinHook),
        ..Native::bound("ruby", Language::Ruby)
    };
    let result = extract_checked("src/test.rb", "def setup\n  include Helpers\nend\n", &native);
    assert_eq!(refs_from(&result, "setup", EdgeKind::Implements), Vec::<&str>::new());
    assert_eq!(refs_from(&result, "setup", EdgeKind::Calls), ["include"]);
}

/// Mirrors the pinned Ruby extractBareCall (languages/ruby.ts 91-117): a statement-level lowercase identifier.
struct RubyBareCall;
impl LanguageHooks for RubyBareCall {
    fn bare_call(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "identifier" {
            return None;
        }
        let parent = node.parent()?;
        let block = ["body_statement", "then", "else", "do", "begin", "rescue", "ensure", "when"];
        if !block.contains(&parent.kind()) {
            return None;
        }
        let name = text(node, *source);
        let skip = ["true", "false", "nil", "self", "super", "__FILE__", "__LINE__", "__dir__"];
        if skip.contains(&name) || name.starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        Some(name.to_string())
    }
}

// Pinned (visitFunctionBody 7517-7531): when the bare-call hook names a callee, the walker records a `calls`
// reference from the enclosing callable at the node's own position; an assignment's right side and a condition are
// not statements, so the hook names nothing there.
#[test]
fn guard_recovery_u3_body_bare_call_hook_calls_are_owned_and_placed_at_the_node() {
    let native = Native {
        functions: &["method"],
        calls: &["call"],
        hooks: Box::new(RubyBareCall),
        ..Native::bound("ruby", Language::Ruby)
    };
    let result = extract_checked(
        "src/test.rb",
        "def run\n  reset\n  x = flush\n  Thing\n  if ok\n    retry_it\n  end\nend\n",
        &native,
    );
    assert_eq!(
        refs_at(&result, "run", EdgeKind::Calls),
        [("reset", 2, 2), ("retry_it", 6, 4)]
    );
}

const DART_MEMBER_READ_SOURCE: &str = "void f(s) {\n  var a = s.area;\n}\n";

/// A simplified pinned dartMemberRead (languages/dart.ts 288-305): `receiver.member` read through a plain-name
/// receiver, placed on the member's name.
struct DartMemberRead;
impl LanguageHooks for DartMemberRead {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        dart_function_body(node)
    }
    fn member_read<'a>(&self, node: Node<'a>, _parent: Option<Node<'a>>, source: &WalkSource<'_>) -> Option<(String, Node<'a>)> {
        if node.kind() != "selector" {
            return None;
        }
        let accessor = node.named_child(0).filter(|c| c.kind() == "unconditional_assignable_selector")?;
        let member = accessor.named_child(0).filter(|c| c.kind() == "identifier")?;
        let receiver = node.prev_named_sibling().filter(|c| c.kind() == "identifier")?;
        let name = format!("{}.{}", text(receiver, *source), text(member, *source));
        Some((name, member))
    }
}

/// Dart writes a function's body as the next sibling of its signature (languages/dart.ts resolveBody 633-646).
fn dart_function_body(node: Node) -> Option<Node> {
    if !matches!(node.kind(), "function_signature" | "method_signature") {
        return None;
    }
    node.next_named_sibling().filter(|n| n.kind() == "function_body")
}

// Pinned (visitFunctionBody 7602-7614): a member read the hook selects is a `references` reference from the
// enclosing callable, at the line and column of the syntax the hook returns (the member name), not the read's start.
#[test]
fn guard_recovery_u3_body_member_read_is_owned_and_placed_at_the_hook_syntax() {
    let native = Native {
        functions: &["function_signature"],
        calls: &[],
        hooks: Box::new(DartMemberRead),
        ..Native::bound("dart", Language::Dart)
    };
    let result = extract_checked("src/test.dart", DART_MEMBER_READ_SOURCE, &native);
    assert_eq!(refs_at(&result, "f", EdgeKind::References), [("s.area", 2, 12)]);
}

struct DartBody;
impl LanguageHooks for DartBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        dart_function_body(node)
    }
}

fn dart_native() -> Native {
    Native {
        functions: &["function_signature"],
        calls: &[],
        hooks: Box::new(DartBody),
        ..Native::bound("dart", Language::Dart)
    }
}

// Pinned (visitFunctionBody 7621-7635 type_identifier branch, isDartTypeName languages/dart.ts 15-20): every type a
// Dart body names, a local's declared type, a cast and a type test, is a `references` reference from the function
// at the type's position; a lowercase built-in such as `int` is not a type reference.
#[test]
fn recovery_u3_body_dart_local_cast_and_type_test_types_are_references() {
    let result = extract_checked(
        "src/test.dart",
        "void f(y) {\n  Report r = make();\n  final s = y as Shape;\n  if (y is Circle) {}\n  int n = 0;\n}\n",
        &dart_native(),
    );
    assert_eq!(
        refs_at(&result, "f", EdgeKind::References),
        [("Report", 2, 2), ("Shape", 3, 17), ("Circle", 4, 11)]
    );
}

// Pinned (visitFunctionBody 7622-7624 relational_operator branch, dartMisparsedGenericCall languages/dart.ts
// 213-258): `ref.read<Repo>(p)`, which the grammar reads as two comparisons, references its type argument at the
// argument's position; a plain comparison `a < B` names no type.
#[test]
fn recovery_u3_body_dart_misparsed_generic_call_references_its_type_argument() {
    let result = extract_checked(
        "src/test.dart",
        "void f(ref, p) {\n  ref.read<Repo>(p);\n  var b = a < B;\n}\n",
        &dart_native(),
    );
    assert_eq!(refs_at(&result, "f", EdgeKind::References), [("Repo", 2, 11)]);
}

// Pinned (visitFunctionBody 7493 "the walk below still descends into it", 7662-7667, 7736-7744): an inherent impl
// in a fn body is walked, so its method is a node that owns its own call, and the enclosing fn owns none.
#[test]
fn guard_recovery_u3_body_rust_impl_methods_in_a_fn_body_own_their_calls() {
    let native = Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "fn outer() {\n    struct L { x: u32 }\n    impl L {\n        fn m(&self) { g(); }\n    }\n}\n",
        &native,
    );
    assert_eq!(refs_from(&result, "m", EdgeKind::Calls), ["g"]);
    assert_eq!(refs_from(&result, "outer", EdgeKind::Calls), Vec::<&str>::new());
}
