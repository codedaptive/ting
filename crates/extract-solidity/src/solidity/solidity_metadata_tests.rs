// codechi:test rit
use super::test_support::with_first;
use super::SolidityExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use ::extract_base::tree_sitter::WalkSource;

fn visibility_of(source: &str) -> Option<Visibility> {
    with_first(source, "function_definition", |n| SolidityExtractor.visibility_in(n, &WalkSource::utf8(source)))
}

#[test]
fn public_and_external_are_public() {
    assert_eq!(visibility_of("contract C { function f() public {} }"), Some(Visibility::Public));
    assert_eq!(visibility_of("contract C { function f() external {} }"), Some(Visibility::Public));
}

#[test]
fn private_and_internal_keep_their_level() {
    assert_eq!(visibility_of("contract C { function f() private {} }"), Some(Visibility::Private));
    assert_eq!(visibility_of("contract C { function f() internal {} }"), Some(Visibility::Internal));
}

#[test]
fn no_visibility_keyword_is_none() {
    assert_eq!(visibility_of("function f() {}"), None);
}

#[test]
fn only_a_constant_variable_declaration_is_const() {
    let source = "uint256 constant FILE_CONST = 42;";
    assert!(with_first(source, "constant_variable_declaration", |n| SolidityExtractor.is_const(n)));
    let source = "contract C { uint256 constant INSIDE = 42; }";
    assert!(!with_first(source, "state_variable_declaration", |n| SolidityExtractor.is_const(n)));
}

#[test]
fn the_signature_hook_is_the_callable_signature() {
    let source = "contract C { function f(uint256 a) external view returns (bool) {} }";
    assert_eq!(
        with_first(source, "function_definition", |n| SolidityExtractor.signature(n, &WalkSource::utf8(source))).as_deref(),
        Some("(uint256 a) external view returns (bool)")
    );
}
