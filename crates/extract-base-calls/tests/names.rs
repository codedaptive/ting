//! `function_call_name` on each language's native call (f2b04c92 tree-sitter.ts:5996-6466).

use extract_base_calls::function_call_name;
fn with_syntax(grammar: &str, source: &str, f: impl FnOnce(Node)) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for(grammar).unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node());
}

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

fn calls<'t>(node: Node<'t>, kind: &str, found: &mut Vec<Node<'t>>) {
    if node.kind() == kind {
        found.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        calls(child, kind, found);
    }
}

/// Each `kind` call's name in pre-order, and whether the reference sits on the call itself.
fn names(grammar: &str, language: Language, kind: &str, source: &str) -> Vec<(String, bool)> {
    let mut named = Vec::new();
    with_syntax(grammar, source, |root| {
        let mut found = Vec::new();
        calls(root, kind, &mut found);
        named = found
            .into_iter()
            .map(|call| {
                let (name, at) = function_call_name(call, &WalkSource::utf8(source), language);
                (name, at.id() == call.id())
            })
            .collect();
    });
    named
}

fn on_call(name: &str) -> (String, bool) {
    (name.to_string(), true)
}

// Pinned (tree-sitter.ts:6020-6022, 6435-6436): a Rust turbofish calls the function it wraps, and a path keeps its
// text without the turbofish.
#[test]
fn callee_names_follow_the_native_grammar() {
    let source = "fn f() { helper::<u8>(1); Store::with_capacity::<u8>(1); Foo::new(); }";
    let found = names("rust", Language::Rust, "call_expression", source);
    assert_eq!(
        found,
        [on_call("helper"), on_call("Store::with_capacity"), on_call("Foo::new")]
    );

    let source = "class K { void M() { Foo.Create(1).Bar(); svc.Run(); } }";
    let found = names("csharp", Language::Csharp, "invocation_expression", source);
    assert_eq!(
        found,
        [on_call("Foo.Create().Bar"), on_call("Foo.Create"), on_call("svc.Run")]
    );

    let found = names("cpp", Language::Cpp, "call_expression", "void f() { a.operator+(b); }");
    assert_eq!(found, [on_call("a.operator+")]);

    assert_eq!(
        names("c", Language::C, "call_expression", "void f() { printf(\"x\"); }"),
        [on_call("printf")]
    );
    assert_eq!(
        names("kotlin", Language::Kotlin, "call_expression", "fun f() { run() }"),
        [on_call("run")]
    );
}

#[test]
fn conversion_names_and_template_calls_preserve_operators() {
    use extract_base_calls::normalize_call_name;
    for (name, language, expected) in [
        ("(*pkg.T)", Language::Go, "pkg.T"),
        ("(**T)", Language::Go, "(**T)"),
        ("ns::fn<T>", Language::Cpp, "ns::fn"),
        ("a.operator<<", Language::Cpp, "a.operator<<"),
        ("make<T>", Language::Typescript, "make<T>"),
    ] {
        assert_eq!(normalize_call_name(name.into(), language), expected);
    }
}
