use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub fn with_tree<T>(language: &str, source: &str, f: impl FnOnce(Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for(language).unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
    f(tree.root_node())
}
pub fn find<'t>(node: Node<'t>, kind: &str) -> Node<'t> {
    if node.kind() == kind {
        return node;
    }
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if n.kind() == kind {
            return n;
        }
        for i in (0..n.named_child_count()).rev() {
            stack.push(n.named_child(i).unwrap());
        }
    }
    panic!("missing {kind} in {}", node.to_sexp());
}
pub fn normalized(language: Language, source: &str, kind: &str) -> Vec<String> {
    with_tree(language.as_str(), source, |root| {
        extract_base_references::normalize_fn_value(
            find(root, kind),
            &extract_base_references::function_ref_spec(language).unwrap(),
            &WalkSource::utf8(source),
            0,
        )
        .into_iter()
        .map(|(name, _, _)| name)
        .collect()
    })
}
use extract_base_references::binding_names;
#[test]
fn declarators_and_local_patterns_contribute_only_the_bound_identifiers() {
    let ts = "const TOKEN = 1;";
    with_tree("typescript", ts, |root| {
        assert_eq!(
            binding_names(find(root, "variable_declarator"), WalkSource::utf8(ts)),
            ["TOKEN"]
        )
    });
    let rust = "fn f() { let TOKEN = 2; }";
    with_tree("rust", rust, |root| {
        assert_eq!(
            binding_names(find(root, "let_declaration"), WalkSource::utf8(rust)),
            ["TOKEN"]
        )
    });
    let c = "int *TOKEN = 0;";
    with_tree("c", c, |root| {
        assert_eq!(binding_names(find(root, "init_declarator"), WalkSource::utf8(c)), ["TOKEN"])
    });
}

#[test]
fn only_static_callback_shapes_survive_normalization() {
    use Language::*;
    for (lang, source, kind, expected) in [
        (
            Java,
            "class C { void f() { use(this::run); } }",
            "method_reference",
            "this.run",
        ),
        (
            Java,
            "class C { void f() { use(Other::run); } }",
            "method_reference",
            "Other::run",
        ),
        (Java, "class C { void f() { use(object::run); } }", "method_reference", ""),
        (Go, "package p\nfunc f(){ use(a.b.c) }", "selector_expression", "a.b.c"),
        (Go, "package p\nfunc f(){ use(f().Handle) }", "selector_expression", ""),
        (Python, "register(obj.method)", "attribute", "obj.method"),
        (Python, "register(f().method)", "attribute", ""),
        (C, "void f(){use(*p);}", "pointer_expression", ""),
        (Cpp, "void f(){use(&ns::fn);}", "pointer_expression", "ns::fn"),
        (Ruby, "method(:a, :b)", "call", ""),
        (Ruby, "skip_before_action :verify", "simple_symbol", "this.verify"),
        (Typescript, "register(this.m);", "member_expression", "this.m"),
        (Typescript, "register(obj.m);", "member_expression", ""),
        (
            Csharp,
            "class C { void f() { use(this.run); } }",
            "member_access_expression",
            "run",
        ),
        (
            Csharp,
            "class C { void f() { use(other.run); } }",
            "member_access_expression",
            "",
        ),
    ] {
        let want = if expected.is_empty() { vec![] } else { vec![expected] };
        assert_eq!(normalized(lang, source, kind), want, "{source}");
    }
}
#[test]
fn php_string_callables_require_a_supported_function_and_argument() {
    assert_eq!(
        normalized(Language::Php, "<?php usort($a, 'compare');", "string"),
        ["compare"]
    );
    assert!(normalized(Language::Php, "<?php unknown('compare');", "string").is_empty());
    assert_eq!(
        normalized(
            Language::Php,
            "<?php use_callback([$this, 'run']);",
            "array_creation_expression"
        ),
        ["this.run"]
    );

    assert!(normalized(Language::Php, "<?php $o->usort($a, 'compare');", "string").is_empty());
    assert_eq!(
        normalized(Language::Php, "<?php array_map('Foo::bar', $xs);", "string"),
        ["Foo::bar"]
    );
}

// Pinned (function-ref.ts phpEnclosingCallName 854-866): a string inside a method call is not a core HOF argument,
// so it names nothing; a scoped `'Cls::m'` string in a core HOF position keeps its scope and skips the gate.
