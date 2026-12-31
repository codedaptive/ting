// codechi:test zut
use super::test_support::{named, refs, run};
use ::shared::{EdgeKind, NodeKind};

#[test]
fn an_import_node_and_a_file_scoped_reference_at_the_anchor() {
    let result = run("{\n  x = import ./x.nix;\n}\n");
    let import = named(&result, NodeKind::Import, "./x.nix");
    assert_eq!(import.signature.as_deref(), Some("import ./x.nix"));
    assert_eq!((import.start_line, import.start_column), (2, 6));
    let imports = refs(&result, EdgeKind::Imports);
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].reference_name, "./x.nix");
    assert_eq!(imports[0].from_node_id, result.nodes[0].id);
    assert_eq!((imports[0].line, imports[0].column), (2, 6));
}

#[test]
fn the_signature_is_the_first_hundred_units_of_the_anchor() {
    let source = format!("callPackage ./p.nix {{ k = \"{}\"; }}", "x".repeat(120));
    let result = run(&source);
    let import = named(&result, NodeKind::Import, "./p.nix");
    let expected = format!("callPackage ./p.nix {{ k = \"{}", "x".repeat(73));
    assert_eq!(import.signature.as_deref(), Some(expected.as_str()));
}
