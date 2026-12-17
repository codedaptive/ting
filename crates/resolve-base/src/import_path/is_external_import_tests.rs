// codechi:test zit
//! `is_external_import`: package or project file.

use serde_json::json;

use super::is_external_import::is_external_import;
use super::test_fixture::project;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn external(
    import: &str,
    language: Language,
    disk: &[(&str, serde_json::Value)],
    from: Option<&str>,
) -> bool {
    let ctx = project(&[], disk);
    is_external_import(import, language, &ctx, &ProjectConfig::default(), from)
}

#[test]
fn a_relative_specifier_is_local_and_a_bare_one_is_a_package() {
    let ts = Language::Typescript;
    assert!(!external("./a", ts, &[], None));
    assert!(!external("../a", ts, &[], None));
    assert!(external("react", ts, &[], None));
    assert!(external("@scope/pkg", ts, &[], None));
    assert!(external("fs", ts, &[], None));
}

#[test]
fn the_conventional_prefixes_are_local() {
    for import in ["@/a", "~/a", "src/a"] {
        assert!(!external(import, Language::Tsx, &[], None), "{import}");
    }
}

#[test]
fn a_project_alias_prefix_is_local_and_a_catch_all_proves_nothing() {
    let prefixed = [(
        "tsconfig.json",
        json!({"compilerOptions": {"paths": {"@lib/*": ["lib/*"]}}}),
    )];
    assert!(!external("@lib/x", Language::Typescript, &prefixed, None));
    let catch_all = [(
        "tsconfig.json",
        json!({"compilerOptions": {"paths": {"*": ["src/*"]}}}),
    )];
    assert!(external("react", Language::Typescript, &catch_all, None));
}

#[test]
fn a_workspace_member_is_local() {
    let disk = [
        ("package.json", json!({"workspaces": ["packages/*"]})),
        ("packages/ui/package.json", json!({"name": "@acme/ui"})),
    ];
    assert!(!external(
        "@acme/ui",
        Language::Typescript,
        &disk,
        Some("apps/a.ts")
    ));
    assert!(!external(
        "@acme/ui/widgets",
        Language::Typescript,
        &disk,
        Some("apps/a.ts")
    ));
}

#[test]
fn a_language_outside_the_es_family_and_c_is_never_external_here() {
    assert!(!external("os", Language::Python, &[], None));
}

#[test]
fn a_c_or_cpp_header_is_external_by_its_name_or_its_name_without_a_trailing_h() {
    for language in [Language::C, Language::Cpp] {
        assert!(external("iostream.h", language, &[], None));
        assert!(external("cstdint", language, &[], None));
        assert!(!external("vector.hpp", language, &[], None));
        assert!(!external("sys/vector", language, &[], None));
    }
}
