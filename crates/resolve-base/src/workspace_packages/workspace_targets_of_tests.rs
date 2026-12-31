// codechi:test zit
//! Import targets: declared entries, the directory form and the package directory.

use super::workspace_packages::WorkspacePackages;
use super::workspace_targets_of::workspace_targets_of;
use super::PackageEntries;

fn ws() -> WorkspacePackages {
    let mut ws = WorkspacePackages::default();
    ws.by_name.insert("@s/ui".into(), "packages/ui".into());
    ws.by_name.insert("data".into(), "core/data".into());
    ws.entry_by_name
        .insert("data".into(), "core/data/Index.ets".into());
    ws.entries_by_dir.insert(
        "packages/ui".into(),
        PackageEntries {
            exports: Some(vec![("./w".into(), vec!["packages/ui/src/w.ts".into()])]),
            main: Some(vec!["packages/ui/src/index.ts".into()]),
        },
    );
    ws
}

#[test]
fn a_package_root_declares_its_main_fields() {
    let t = workspace_targets_of("@s/ui", &ws(), None).unwrap();
    assert_eq!(t.declared, ["packages/ui/src/index.ts"]);
    assert_eq!(
        (t.directory.as_str(), t.package_dir.as_str()),
        ("packages/ui", "packages/ui")
    );
}

#[test]
fn a_subpath_reads_exports_and_keeps_the_directory_form() {
    let t = workspace_targets_of("@s/ui/w", &ws(), None).unwrap();
    assert_eq!(t.declared, ["packages/ui/src/w.ts"]);
    assert_eq!(t.directory, "packages/ui/w");
    assert!(workspace_targets_of("@s/ui/other", &ws(), None)
        .unwrap()
        .declared
        .is_empty());
}

#[test]
fn a_bare_ohpm_member_declares_its_entry_and_an_unknown_name_is_none() {
    assert_eq!(
        workspace_targets_of("data", &ws(), None).unwrap().declared,
        ["core/data/Index.ets"]
    );
    assert!(workspace_targets_of("nope", &ws(), None).is_none());
}
