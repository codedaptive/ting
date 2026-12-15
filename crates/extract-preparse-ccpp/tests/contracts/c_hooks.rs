//! Fork c-cpp.ts:565-628 at 4fdda779, C extractor hooks.

use extract_preparse_ccpp::CExtractor;
use extract_base::tree_sitter::extract_tree_sitter;
use extract_base_context::LanguageHooks;
use ::shared_model::NodeKind;
use extract_base_positions::WalkSource;

#[test]
fn c_hooks_name_anonymous_definitions_and_classify_typedefs() {
    let source = "struct { int x; } point; typedef union { int x; } Value;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let declaration = root.named_child(0).unwrap();
    let ty = declaration.child_by_field_name("type").unwrap();
    assert_eq!(CExtractor.resolve_name(ty, &WalkSource::utf8(source)).as_deref(), Some("point"));
    assert_eq!(CExtractor.resolve_name(root, &WalkSource::utf8(source)), None);
    assert_eq!(CExtractor.declaration_wrapper(ty).map(|n| n.id()), Some(declaration.id()));
    assert_eq!(CExtractor.type_alias_kind(root.named_child(1).unwrap(), &WalkSource::utf8(source)), Some(NodeKind::Union));
    assert_eq!(CExtractor.type_alias_kind(declaration, &WalkSource::utf8(source)), Some(NodeKind::Struct));
    assert_eq!(CExtractor.recover_mangled_name("Ret name()".into()), "name");
    assert_eq!(CExtractor.pre_parse(source, "sample.c"), source);
}

#[test]
fn c_include_hook_emits_system_and_quoted_imports() {
    let result = extract_tree_sitter("sample.c", "#include <stdio.h>\n#include \"local.h\"\n#include HEADER\n", &CExtractor);
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["stdio.h", "local.h"]);
}
