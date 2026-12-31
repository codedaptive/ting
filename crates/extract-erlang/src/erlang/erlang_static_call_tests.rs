// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn quoted_atoms_and_self_module_are_static_but_variable_modules_are_silent() {
    let result =
        run("-module(m). f(Mod, F) -> 'other':'go'(1), ?MODULE:local(), Mod:dynamic(), F().");
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["other::go/1", "local/0"]
    );
}
