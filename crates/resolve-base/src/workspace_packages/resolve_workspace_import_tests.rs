// codechi:test zit
//! Workspace import rewrites: a member directory with the subpath, an ohpm entry, scoped path dependencies.

use super::resolve_workspace_import::resolve_workspace_import;
use super::workspace_packages::WorkspacePackages;

fn ws() -> WorkspacePackages {
    let mut ws = WorkspacePackages::default();
    ws.by_name.insert("@scope/ui".into(), "packages/ui".into());
    ws.by_name.insert("data".into(), "core/data".into());
    ws.by_name.insert("slashy".into(), "pkgs/".into());
    ws.entry_by_name
        .insert("data".into(), "core/data/Index.ets".into());
    ws.scoped_by_name.insert(
        "apps/a".into(),
        [("shared".to_string(), "libs/shared".to_string())].into(),
    );
    ws
}

#[test]
fn a_member_import_keeps_its_subpath() {
    assert_eq!(
        resolve_workspace_import("@scope/ui", &ws(), None).as_deref(),
        Some("packages/ui")
    );
    assert_eq!(
        resolve_workspace_import("@scope/ui/widgets", &ws(), None).as_deref(),
        Some("packages/ui/widgets")
    );
}

#[test]
fn a_bare_ohpm_member_resolves_to_its_declared_entry_but_a_subpath_does_not() {
    assert_eq!(
        resolve_workspace_import("data", &ws(), None).as_deref(),
        Some("core/data/Index.ets")
    );
    assert_eq!(
        resolve_workspace_import("data/sub", &ws(), None).as_deref(),
        Some("core/data/sub")
    );
}

#[test]
fn slashes_collapse_and_an_unknown_name_is_none() {
    assert_eq!(
        resolve_workspace_import("slashy/x", &ws(), None).as_deref(),
        Some("pkgs/x")
    );
    assert_eq!(resolve_workspace_import("zzz", &ws(), None), None);
}

#[test]
fn a_scoped_dependency_is_seen_only_from_files_under_its_manifest() {
    assert_eq!(
        resolve_workspace_import("shared/x", &ws(), Some("apps/a/src/m.ts")).as_deref(),
        Some("libs/shared/x")
    );
    assert_eq!(
        resolve_workspace_import("shared/x", &ws(), Some("apps/b/src/m.ts")),
        None
    );
}
