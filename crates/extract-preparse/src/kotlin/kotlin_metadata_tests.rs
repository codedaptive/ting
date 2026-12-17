// codechi:test rit
//! Fork kotlin.ts:497-562 at 4fdda779, Kotlin metadata hooks.

use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use super::KotlinExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_flags_visibility_and_types() {
    let source = "suspend fun load(id: Int): User? = null\nprivate fun plain() {}\n";
    let tree = parse_kotlin(source);
    let functions = nodes_of_kind(tree.root_node(), "function_declaration");
    let k = KotlinExtractor;
    assert_eq!(k.is_async_in(functions[0], &WalkSource::utf8(source)), Some(true));
    assert_eq!(k.is_async_in(functions[1], &WalkSource::utf8(source)), Some(false));
    assert_eq!(k.is_static_in(functions[0], &WalkSource::utf8(source)), Some(false));
    assert_eq!(k.visibility_in(functions[0], &WalkSource::utf8(source)), Some(Visibility::Public));
    assert_eq!(k.visibility_in(functions[1], &WalkSource::utf8(source)), Some(Visibility::Private));
    assert_eq!(k.signature(functions[0], &WalkSource::utf8(source)).as_deref(), Some("(id: Int): User?"));
    assert_eq!(k.return_type(functions[0], &WalkSource::utf8(source)).as_deref(), Some("User"));
}

#[test]
fn zut_only_platform_modifier_keywords_are_modifiers() {
    let source = "expect fun a(): Int\nactual fun b(): Int = 1\n@Named(\"actual\") fun c() {}\n";
    let tree = parse_kotlin(source);
    let got: Vec<Vec<String>> = nodes_of_kind(tree.root_node(), "function_declaration")
        .into_iter()
        .map(|f| KotlinExtractor.modifiers(f))
        .collect();
    assert_eq!(got, [vec!["expect".to_string()], vec!["actual".to_string()], vec![]]);
}
