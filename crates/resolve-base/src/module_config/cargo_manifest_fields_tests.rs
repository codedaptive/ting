// codechi:test zut
use super::cargo_manifest_fields::cargo_manifest_fields;

#[test]
fn zut_cargo_manifest_fields_matches_worked_example() {
    let text = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[dependencies]\nserde = \"1\"\ncore = { path = \"crates/core\", package = \"app-core\" }\n";
    assert_eq!(cargo_manifest_fields(text), r#"[[],"app",{"bins":[],"others":[],"lib":"src/lib.rs"},[{"key":"serde","pkg":"serde","workspace":false,"kind":"normal"},{"key":"core","pkg":"app_core","workspace":false,"kind":"normal","path":"crates/core"}]]"#);
}

#[test]
fn zut_cargo_manifest_fields_workspace_only_uses_null_package() {
    assert_eq!(cargo_manifest_fields("[workspace]\nmembers = [\"crates/*\"]\n"), r#"[["crates/*"],null,{"bins":[],"others":[]},[]]"#);
}

#[test]
fn zut_cargo_manifest_fields_preserves_target_and_dependency_shapes() {
    let text = "[package]\nname = \"demo\"\n\n[lib]\npath = \"lib.rs\"\n\n[[bin]]\npath = \"bin.rs\"\n\n[[example]]\npath = \"example.rs\"\n\n[dependencies]\na = { workspace = true }\n\n[dev-dependencies]\nb = \"1\"\n\n[build-dependencies]\nc = \"1\"\n\n[workspace.dependencies]\nd = { path = \"vendor/d\" }\n";
    assert_eq!(cargo_manifest_fields(text), r#"[[],"demo",{"bins":["bin.rs"],"others":["example.rs"],"lib":"lib.rs"},[{"key":"a","pkg":"a","workspace":true,"kind":"normal"},{"key":"b","pkg":"b","workspace":false,"kind":"dev"},{"key":"c","pkg":"c","workspace":false,"kind":"build"},{"key":"d","pkg":"d","workspace":false,"kind":"workspace","path":"vendor/d"}]]"#);
}

#[test]
fn zut_cargo_manifest_fields_lib_name_changes_digest() {
    let other = "[package]\nname = \"axum-core\"\n\n[lib]\nname = \"other\"\n";
    let another = "[package]\nname = \"axum-core\"\n\n[lib]\nname = \"another\"\n";
    assert_eq!(cargo_manifest_fields(other), "[[],\"axum-core\",{\"bins\":[],\"others\":[]},[]]\n\"other\"");
    assert_ne!(cargo_manifest_fields(other), cargo_manifest_fields(another));
}
