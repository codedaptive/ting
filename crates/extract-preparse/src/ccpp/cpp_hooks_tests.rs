// codechi:test rit
//! Fork c-cpp.ts:2972-3092 at 4fdda779, C++ extractor hooks.

use super::CppExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter, LanguageHooks};
use ::shared::NodeKind;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn cpp_hooks_resolve_names_receivers_and_class_scope() {
    let source = "void ns::Foo::bar() {} struct SkipList<Key>::Node {}; struct { int x; } point; typedef union { int x; } Value;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let method = root.named_child(0).unwrap();
    let nested = root.named_child(1).unwrap();
    let declaration = root.named_child(2).unwrap();
    let ty = declaration.child_by_field_name("type").unwrap();
    assert_eq!(CppExtractor.resolve_name(method, &WalkSource::utf8(source)).as_deref(), Some("bar"));
    assert_eq!(CppExtractor.receiver_type(method, &WalkSource::utf8(source)).as_deref(), Some("ns::Foo"));
    assert_eq!(CppExtractor.resolve_name(nested, &WalkSource::utf8(source)).as_deref(), Some("Node"));
    assert_eq!(CppExtractor.class_scope(nested, &WalkSource::utf8(source)).as_deref(), Some("SkipList"));
    assert_eq!(CppExtractor.resolve_name(ty, &WalkSource::utf8(source)).as_deref(), Some("point"));
    assert_eq!(CppExtractor.declaration_wrapper(ty).map(|n| n.id()), Some(declaration.id()));
    assert_eq!(CppExtractor.type_alias_kind(root.named_child(3).unwrap(), &WalkSource::utf8(source)), Some(NodeKind::Union));
    assert_eq!(CppExtractor.recover_mangled_name("Ret name()".into()), "name");
    assert_eq!(CppExtractor.pre_parse(source, "sample.cpp"), source);
}

#[test]
fn cpp_hooks_classify_pure_virtuals_and_reject_misparsed_names() {
    let source = "class C { virtual int read() = 0; int value; }; void good() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let body = root.named_child(0).unwrap().child_by_field_name("body").unwrap();
    assert_eq!(CppExtractor.classify_method_in(body.named_child(0).unwrap(), &WalkSource::utf8(source)), Some(NodeKind::Method));
    assert_eq!(CppExtractor.classify_method_in(body.named_child(1).unwrap(), &WalkSource::utf8(source)), None);
    assert_eq!(CppExtractor.classify_method_in(root.named_child(1).unwrap(), &WalkSource::utf8(source)), Some(NodeKind::Method));
    for name in ["namespace detail", "switch", "if", "for", "while", "do", "case", "return"] {
        assert!(CppExtractor.misparsed_function(name, root.named_child(1).unwrap(), &WalkSource::utf8(source)));
    }
    assert!(!CppExtractor.misparsed_function("good", root.named_child(1).unwrap(), &WalkSource::utf8(source)));
}

#[test]
fn cpp_include_hook_emits_system_and_quoted_imports() {
    let result = extract_tree_sitter("sample.cpp", "#include <iostream>\n#include \"local.h\"\n#include HEADER\n", &CppExtractor);
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["iostream", "local.h"]);
}
