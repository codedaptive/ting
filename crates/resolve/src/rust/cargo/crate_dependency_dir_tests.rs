// codechi:test rit
use super::crate_dependency_dir::crate_dependency_dir;
use ::resolve_base::cargo_manifest::DependencyKind;
use super::graph_build::GraphBuild;
use ::resolve_base::cargo_manifest::ManifestDependency;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

fn dep(key: &str, path: Option<&str>, workspace: bool) -> ManifestDependency {
    ManifestDependency { key: key.into(), pkg: key.into(), renamed: false, path: path.map(String::from), workspace, kind: DependencyKind::Normal }
}

#[test]
fn a_dependency_is_found_by_its_path_or_its_workspace_entry_or_its_name() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("types/Cargo.toml", "[package]\nname = \"types\"\n");
    ctx.add_disk_file("helper/Cargo.toml", "[package]\nname = \"helper\"\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut build = GraphBuild::default();
    let found = crate_dependency_dir(cx, "app", &dep("types", Some("../types"), false), None, &mut build);
    assert_eq!(found.as_deref(), Some("types"));
    let shared = dep("helper", Some("helper"), false);
    let found = crate_dependency_dir(cx, "app", &dep("helper", None, true), Some(&shared), &mut build);
    assert_eq!(found.as_deref(), Some("helper"));
    let found = crate_dependency_dir(cx, "app", &dep("types", None, false), None, &mut build);
    assert_eq!(found.as_deref(), Some("types"));
}

#[test]
fn a_path_out_of_the_project_or_a_crate_from_outside_is_none() {
    let ctx = MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut build = GraphBuild::default();
    assert_eq!(crate_dependency_dir(cx, "", &dep("x", Some("../x"), false), None, &mut build), None);
    assert_eq!(crate_dependency_dir(cx, "app", &dep("serde", None, false), None, &mut build), None);
}
