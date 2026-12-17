// codechi:test rit
use super::test_support::{named, run, with_first};
use super::SolidityExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::NodeKind;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn a_constructor_is_named_constructor() {
    let source = "contract C { constructor() {} }";
    assert_eq!(
        with_first(source, "constructor_definition", |n| SolidityExtractor.resolve_name(n, &WalkSource::utf8(source))).as_deref(),
        Some("constructor")
    );
}

#[test]
fn a_receive_is_named_by_its_keyword() {
    let source = "contract C { receive() external payable {} }";
    assert_eq!(
        with_first(source, "fallback_receive_definition", |n| SolidityExtractor.resolve_name(n, &WalkSource::utf8(source))).as_deref(),
        Some("receive")
    );
}

#[test]
fn a_named_function_is_left_to_the_name_field() {
    let source = "contract C { function f() public {} }";
    assert_eq!(with_first(source, "function_definition", |n| SolidityExtractor.resolve_name(n, &WalkSource::utf8(source))), None);
}

#[test]
fn nameless_callables_become_methods() {
    let result = run("contract C { constructor() {} fallback() external {} receive() external payable {} }");
    for name in ["constructor", "fallback", "receive"] {
        assert_eq!(named(&result, NodeKind::Method, name).qualified_name, format!("C::{name}"));
    }
}

#[test]
fn an_import_becomes_an_import_node_named_by_its_path() {
    let result = run("import \"./Context.sol\";");
    named(&result, NodeKind::Import, "./Context.sol");
}

#[test]
fn a_file_level_constant_is_a_constant() {
    let result = run("uint256 constant FILE_CONST = 42;");
    named(&result, NodeKind::Constant, "FILE_CONST");
}
