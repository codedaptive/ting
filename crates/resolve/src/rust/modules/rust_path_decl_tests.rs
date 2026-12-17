// codechi:test zut
use super::rust_path_decl::RustPathDecl;

// fork 4fdda779 name-matcher.ts:10087-10098
#[test]
fn zut_decl_retains_its_file_offset_name_and_target() {
    let decl = RustPathDecl { file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()) };
    assert_eq!(decl.clone(), RustPathDecl { file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()) });
}
