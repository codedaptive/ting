// codechi:test zit
//! The nearest manifest's path dependency beats a member of the same name; the longest name wins.

use super::match_package::match_package;
use super::workspace_packages::WorkspacePackages;

fn ws() -> WorkspacePackages {
    let mut ws = WorkspacePackages::default();
    ws.by_name
        .insert("left-pad".into(), "packages/real-left-pad".into());
    ws.by_name.insert("@s/ui".into(), "packages/ui".into());
    ws.by_name
        .insert("@s/ui/core".into(), "packages/ui-core".into());
    ws.scoped_by_name.insert(
        "fixtures/a".into(),
        [("left-pad".to_string(), "fixtures/stub".to_string())].into(),
    );
    ws
}

#[test]
fn a_manifest_above_the_file_scopes_its_path_dependencies() {
    let got = match_package("left-pad", &ws(), Some("fixtures/a/src/x.ts"));
    assert_eq!(got, Some(("left-pad".into(), "fixtures/stub".into())));
}

#[test]
fn another_file_sees_the_workspace_member() {
    let got = match_package("left-pad", &ws(), Some("src/x.ts"));
    assert_eq!(
        got,
        Some(("left-pad".into(), "packages/real-left-pad".into()))
    );
    assert_eq!(match_package("left-pad", &ws(), None), got);
}

#[test]
fn the_longest_package_name_wins() {
    assert_eq!(
        match_package("@s/ui/core/x", &ws(), None).unwrap().1,
        "packages/ui-core"
    );
    assert_eq!(
        match_package("@s/ui/widgets", &ws(), None).unwrap().1,
        "packages/ui"
    );
    assert_eq!(match_package("nothing", &ws(), None), None);
}
