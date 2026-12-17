// codechi:test zit
//! An ohpm member's `main`, as a project-relative path that stays in the project.

use super::read_ohpm_main::read_ohpm_main;
use crate::test_support::disk_context;

fn main_of(manifest: &str) -> Option<String> {
    read_ohpm_main(
        &disk_context(&[("core/data/oh-package.json5", manifest.into())]),
        "core/data",
    )
}

#[test]
fn main_is_made_project_relative() {
    assert_eq!(
        main_of(r#"{ "name": "data", "main": "Index.ets", }"#).as_deref(),
        Some("core/data/Index.ets")
    );
    assert_eq!(
        main_of(
            r#"{ // c
        "main": " ./src/Index.ets " }"#
        )
        .as_deref(),
        Some("core/data/src/Index.ets")
    );
}

#[test]
fn a_missing_blank_or_escaping_main_is_none() {
    assert_eq!(main_of(r#"{"name": "data"}"#), None);
    assert_eq!(main_of(r#"{"main": "  "}"#), None);
    assert_eq!(main_of(r#"{"main": "../../../x.ets"}"#), None);
    assert_eq!(read_ohpm_main(&disk_context(&[]), "core/data"), None);
}
