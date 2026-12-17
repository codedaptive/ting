// codechi:test rit
//! Test-only C++ local function-pointer bindings (recovery U3): `auto k = &fn;` and `k = &other;` in a body record the
//! address-of targets for the enclosing symbol, and a later `k(…)` calls every recorded target instead of `k`. Pin:
//! f2b04c92 src/extraction/tree-sitter.ts recordCppFnPtrBinding 7285-7312, its callers in visitFunctionBody
//! 7573-7594 and the call consumer in extractCall 6502-6515.

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Test-only C/C++ naming: a function_definition is named by its function_declarator's own declarator, as the
/// pinned extractNameRaw does through the C/C++ `declarator` name field (tree-sitter.ts 125-153) for the plain
/// declarators these fixtures use.
struct DeclaratorName;
impl LanguageHooks for DeclaratorName {
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "function_definition" {
            return None;
        }
        let declarator = node.child_by_field_name("declarator")?;
        let name = declarator.child_by_field_name("declarator")?;
        Some(source.node_text(name).to_string())
    }
}

fn native(grammar_id: &'static str, language: Language) -> Native {
    Native {
        functions: &["function_definition"],
        hooks: Box::new(DeclaratorName),
        ..Native::new(grammar_id, language)
    }
}

/// The `calls` refs from every node named `owner`, in emission order, with line and column.
fn calls_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32, u32)> {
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
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

fn call_names<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let mut names: Vec<&str> = calls_in(result, owner).into_iter().map(|(name, _, _)| name).collect();
    names.sort();
    names
}

// Pinned (recordCppFnPtrBinding 7286-7311 with the declaration and assignment callers 7573-7594, consumed at
// extractCall 6502-6515): the declared target and the branch reassignment both accumulate, and the call through `k`
// emits one call per target in insertion order at the call node's position.
#[test]
fn recovery_u3_cpp_call_through_a_bound_local_calls_every_assigned_target() {
    let source = "void launch(bool fast) {\n  auto k = &kernel_a;\n  if (fast) k = &kernel_b;\n  k(1);\n}";
    let result = extract_checked("src/k.cpp", source, &native("cpp", Language::Cpp));
    assert_eq!(calls_in(&result, "launch"), [("kernel_a", 4, 2), ("kernel_b", 4, 2)]);
}

// Pinned (recordCppFnPtrBinding 7288-7299, stripCppTemplateArgs at languages/c-cpp.ts 373-383): a template_function
// and a qualified_identifier argument are accepted, with every template argument list removed.
#[test]
fn recovery_u3_cpp_template_and_qualified_targets_drop_their_template_arguments() {
    let source = "void tpl() { auto t = &ns::kern<float, 4>; t(); auto g = &run<int>; g(); }";
    let result = extract_checked("src/k.cpp", source, &native("cpp", Language::Cpp));
    assert_eq!(call_names(&result, "tpl"), ["ns::kern", "run"]);
}

// Pinned (recordCppFnPtrBinding 7286-7300 and the identifier-declarator gate at 7579): a dereference, a member
// address, a self address and a function-pointer declarator record nothing, so each call keeps the local's name.
#[test]
fn guard_recovery_u3_cpp_unaccepted_bindings_keep_the_local_callee() {
    let source = "void neg() {\n  auto d = *table;\n  d();\n  auto m = &obj.method;\n  m();\n  auto s = &s;\n  s();\n  void (*p)(int) = &kernel_a;\n  p(1);\n}";
    let result = extract_checked("src/k.cpp", source, &native("cpp", Language::Cpp));
    assert_eq!(call_names(&result, "neg"), ["d", "m", "p", "s"]);
}

// Pinned (recordCppFnPtrBinding 7298-7307, keyed by the current symbol): a binding made in one function does not
// redirect a call of the same local name in another.
#[test]
fn guard_recovery_u3_cpp_bindings_are_scoped_to_the_enclosing_symbol() {
    let source = "void launch() { auto k = &kernel_a; }\nvoid other() { k(2); }";
    let result = extract_checked("src/k.cpp", source, &native("cpp", Language::Cpp));
    assert_eq!(call_names(&result, "other"), ["k"]);
}

// Pinned (visitFunctionBody 7573, `this.language === 'cpp'`): C records no binding, so `p = &a; p(1);` calls `p`.
#[test]
fn guard_recovery_u3_c_assigned_address_of_is_not_a_binding() {
    let source = "void f(void) { void (*p)(int); p = &a; p(1); }";
    let result = extract_checked("src/k.c", source, &native("c", Language::C));
    assert_eq!(call_names(&result, "f"), ["p"]);
}
