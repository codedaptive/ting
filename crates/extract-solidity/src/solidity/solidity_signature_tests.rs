// codechi:test rit
use super::solidity_signature;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn parameters_then_visibility_mutability_and_returns() {
    let source = "library L { function add(uint256 a, uint256 b) internal pure returns (uint256) { return a + b; } }";
    assert_eq!(
        with_first(source, "function_definition", |n| solidity_signature(n, &WalkSource::utf8(source))),
        "(uint256 a, uint256 b) internal pure returns (uint256)"
    );
}

#[test]
fn absent_parts_are_left_out() {
    let source = "contract C { function withdraw(uint256 amount) external {} }";
    assert_eq!(
        with_first(source, "function_definition", |n| solidity_signature(n, &WalkSource::utf8(source))),
        "(uint256 amount) external"
    );
}

#[test]
fn a_callable_without_parameters_is_empty_parens() {
    let source = "contract C { modifier onlyOwner() { _; } }";
    assert_eq!(with_first(source, "modifier_definition", |n| solidity_signature(n, &WalkSource::utf8(source))), "()");
}

#[test]
fn a_constructor_lists_its_parameters() {
    let source = "contract C { constructor(address _token) {} }";
    assert_eq!(
        with_first(source, "constructor_definition", |n| solidity_signature(n, &WalkSource::utf8(source))),
        "(address _token)"
    );
}
