// codechi:test rit
use super::inheritance_ancestors;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn each_ancestor_is_named_in_order() {
    let source = "contract Token is ERC20, Ownable {}";
    let names = with_first(source, "contract_declaration", |n| inheritance_ancestors(n, &WalkSource::utf8(source)));
    assert_eq!(names, ["ERC20", "Ownable"]);
}

#[test]
fn a_scoped_ancestor_is_named_by_its_last_segment() {
    let source = "contract Token is Lib.Base {}";
    let names = with_first(source, "contract_declaration", |n| inheritance_ancestors(n, &WalkSource::utf8(source)));
    assert_eq!(names, ["Base"]);
}

#[test]
fn a_contract_without_is_has_no_ancestors() {
    let source = "contract Token {}";
    let names = with_first(source, "contract_declaration", |n| inheritance_ancestors(n, &WalkSource::utf8(source)));
    assert!(names.is_empty());
}
