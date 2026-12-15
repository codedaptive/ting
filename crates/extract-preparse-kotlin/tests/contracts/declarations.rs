//! Kotlin walker cases from the fork at 4fdda779. They run the whole walker, so they are integration tests.

use extract_preparse_kotlin::KotlinExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind, Visibility};

fn call_owners<'a>(result: &'a ExtractionResult, name: &str) -> Vec<&'a str> {
    let mut owners: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == name)
        .map(|r| result.nodes.iter().find(|n| n.id == r.from_node_id).unwrap().name.as_str())
        .collect();
    owners.sort_unstable();
    owners
}

#[test]
fn zit_kotlin_suspend_is_async() {
    let result = extract_tree_sitter("loader.kt", "suspend fun loadData(): List<String> {\n    delay(1000)\n    return listOf(\"a\", \"b\", \"c\")\n}\n", &KotlinExtractor);
    let f = result.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "loadData").unwrap();
    assert_eq!(f.is_async, Some(true));
}

#[test]
fn zit_kotlin_fun_interface_and_method() {
    let result = extract_tree_sitter("listener.kt", "\nfun interface OnObjectRetainedListener {\n  fun onObjectRetained()\n}\n", &KotlinExtractor);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "OnObjectRetainedListener"));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.qualified_name == "OnObjectRetainedListener::onObjectRetained"));
}

#[test]
fn zit_kotlin_fun_interface_does_not_swallow_following_interface() {
    let source = "package p\n\nfun interface Transformer {\n    fun transform(x: Int): Int\n}\n\n/** Next. */\ninterface Sink {\n    fun put(x: Int)\n}\n\nfun after() { work() }\n";
    let result = extract_tree_sitter("src/FunIface.kt", source, &KotlinExtractor);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Transformer"));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Sink"));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.qualified_name.ends_with("Sink::put")));
}

#[test]
fn zit_kotlin_fun_interface_with_annotated_method() {
    let source = "\nimport java.io.IOException\n\nfun interface Interceptor {\n  @Throws(IOException::class)\n  fun intercept(chain: Chain): Response\n}\n";
    let result = extract_tree_sitter("interceptor.kt", source, &KotlinExtractor);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Interceptor"));
}

#[test]
fn zit_kotlin_parent_interface_keeps_methods_with_nested_fun_interface() {
    let source = "\ninterface WebSocket {\n  fun request(): Request\n  fun send(text: String): Boolean\n  fun cancel()\n  fun interface Factory {\n    fun newWebSocket(request: Request): WebSocket\n  }\n}\n";
    let result = extract_tree_sitter("websocket.kt", source, &KotlinExtractor);
    for name in ["request", "send", "cancel"] {
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == name && n.qualified_name.starts_with("WebSocket::")), "{name}");
    }
}

#[test]
fn a_package_qualifies_declarations_only_when_present() {
    let source = "\npackage com.example.foo\n\nclass Bar {\n  fun greet(): String = \"hi\"\n}\n\nfun util(): Int = 42\n";
    let result = extract_tree_sitter("Bar.kt", source, &KotlinExtractor);
    for (kind, name, qualified) in [(NodeKind::Namespace, "com.example.foo", "com.example.foo"), (NodeKind::Class, "Bar", "com.example.foo::Bar"), (NodeKind::Method, "greet", "com.example.foo::Bar::greet"), (NodeKind::Function, "util", "com.example.foo::util")] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified), "{name}");
    }

    let result = extract_tree_sitter("Bar.kt", "\nclass Bar {\n  fun greet() = \"hi\"\n}\n", &KotlinExtractor);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Namespace));
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.qualified_name == "Bar"));
}

#[test]
fn import_names_exclude_the_alias_or_wildcard_but_signatures_keep_them() {
    for (name, suffix) in [
        ("java.io.IOException", ""),
        ("okhttp3.Request.Builder", " as RequestBuilder"),
        ("java.util.concurrent.TimeUnit", ".*"),
    ] {
        let source = format!("import {name}{suffix}");
        let result = extract_tree_sitter("Main.kt", &source, &KotlinExtractor);
        let import = result.nodes.iter().find(|n| n.kind == NodeKind::Import).unwrap();
        assert_eq!(import.name, name);
        assert_eq!(import.signature.as_deref(), Some(source.as_str()));
    }
}

// src/extraction/languages/kotlin.ts:92
#[test]
fn zit_kotlin_property_kind_follows_enclosing_scope() {
    let source = "val topVal: Int = 3\nvar topVar = 1\nclass WidgetK {\n    val area: Int = 3\n    var label: String? = null\n    companion object {\n        val SHARED = 1\n        var count = 0\n    }\n}\nobject Registry {\n    val instances = 1\n    var count = 0\n}\n";
    let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
    for (kind, qn) in [(NodeKind::Constant, "topVal"), (NodeKind::Variable, "topVar"), (NodeKind::Field, "WidgetK::area"), (NodeKind::Field, "WidgetK::label")] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qn), "{qn}");
    }
    for (kind, name) in [(NodeKind::Constant, "SHARED"), (NodeKind::Constant, "instances"), (NodeKind::Variable, "count")] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name), "{name}");
    }
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable && n.name == "count").count(), 2);
}

mod properties;
