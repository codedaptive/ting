// codechi:test zit
//! Test-only reach guards for the recovery U3 call tests whose red record shows no call at all (Kotlin, Swift, Ruby,
//! PHP). With no call types configured, the walker hands every body node to the `bare_call` hook (f2b04c92
//! src/extraction/tree-sitter.ts visitFunctionBody 7518-7531); a hook that names each call node by its text proves the
//! body is walked down to the call and owned by the function, so an empty call list elsewhere is the call port's gap.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::edges_in;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Names every call-shaped node by its source text; finds a Kotlin body by its `function_body` child.
struct CallSeen;
impl LanguageHooks for CallSeen {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .find(|n| n.kind() == "function_body")
    }
    fn bare_call(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        matches!(node.kind(), "call_expression" | "call" | "member_call_expression")
            .then(|| source.node_text(node).to_string())
    }
}

fn reach(grammar_id: &'static str, language: Language, functions: &'static [&'static str]) -> Native {
    Native {
        functions,
        methods: &["method_declaration"],
        classes: &["class_declaration"],
        calls: &[],
        hooks: Box::new(CallSeen),
        ..Native::bound(grammar_id, language)
    }
}

// Pinned (visitFunctionBody 7518-7531): the Kotlin and Swift bodies are walked to their call nodes.
#[test]
fn guard_recovery_u3_kotlin_and_swift_bodies_reach_their_calls() {
    let kotlin = reach("kotlin", Language::Kotlin, &["function_declaration"]);
    let result = extract_checked("src/test.kt", "fun f() { make() }", &kotlin);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make()"]);
    let swift = reach("swift", Language::Swift, &["function_declaration"]);
    let result = extract_checked("src/test.swift", "func f() { make() }", &swift);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["make()"]);
}

// Pinned (visitFunctionBody 7518-7531): a Ruby method body and a PHP method body are walked to their call nodes.
#[test]
fn guard_recovery_u3_ruby_and_php_bodies_reach_their_calls() {
    let ruby = reach("ruby", Language::Ruby, &["method"]);
    let result = extract_checked("src/test.rb", "def f\n  obj.send(1)\nend\n", &ruby);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["obj.send(1)"]);
    let php = reach("php", Language::Php, &["function_definition"]);
    let result = extract_checked("src/test.php", "<?php class C { function g() { $this->a(); } }", &php);
    assert_eq!(edges_in(&result, "g", EdgeKind::Calls), ["$this->a()"]);
}
