// codechi:test zut
use super::test_support::{kinds_and_names, named, ref_names, run};
use ::shared::{EdgeKind, NodeKind};

/// Fork __tests__/extraction.test.ts:363-378.
#[test]
fn each_inherited_name_is_a_variable() {
    let result = run("\nlet\n  inherit lib;\n  inherit (pkgs) stdenv writeShellScriptBin;\nin\nstdenv.mkDerivation {}\n");
    for name in ["lib", "stdenv", "writeShellScriptBin"] {
        assert_eq!(named(&result, NodeKind::Variable, name).is_exported, Some(false), "{name}");
    }
}

/// Fork __tests__/extraction.test.ts:441-466 (`inherit (lib) licenses;` in the returned set).
#[test]
fn inherited_into_the_returned_set_is_exported_and_the_source_is_walked() {
    let result = run("{ inherit (f x) licenses; }");
    assert_eq!(kinds_and_names(&result), [(NodeKind::Variable, "licenses")]);
    assert_eq!(named(&result, NodeKind::Variable, "licenses").is_exported, Some(true));
    assert_eq!(ref_names(&result, EdgeKind::Calls), ["f"]);
}
