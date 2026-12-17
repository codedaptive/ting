// codechi:test rit
use super::solidity_import;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn a_plain_import_names_its_path() {
    let source = "import \"./Context.sol\";";
    let info = with_first(source, "import_directive", |n| solidity_import(n, &WalkSource::utf8(source))).unwrap();
    assert_eq!(info.module_name, "./Context.sol");
    assert_eq!(info.signature, "import \"./Context.sol\";");
    assert!(!info.handled_refs);
}

#[test]
fn a_symbolic_import_names_the_file_not_the_symbol() {
    let source = "import {IERC20} from '@openzeppelin/contracts/token/ERC20/IERC20.sol';";
    let info = with_first(source, "import_directive", |n| solidity_import(n, &WalkSource::utf8(source))).unwrap();
    assert_eq!(info.module_name, "@openzeppelin/contracts/token/ERC20/IERC20.sol");
}

#[test]
fn a_namespace_import_names_the_file() {
    let source = "import * as Lib from \"./Lib.sol\";";
    let info = with_first(source, "import_directive", |n| solidity_import(n, &WalkSource::utf8(source))).unwrap();
    assert_eq!(info.module_name, "./Lib.sol");
}

#[test]
fn an_empty_path_is_declined() {
    let source = "import \"\";";
    assert!(with_first(source, "import_directive", |n| solidity_import(n, &WalkSource::utf8(source))).is_none());
}
