// codechi:test zit
//! `resolve_from_own_config`: a package-looking specifier read through the app's config.

use serde_json::json;

use super::resolve_from_own_config::resolve_from_own_config;
use super::test_fixture::project;
use crate::project_config::ProjectConfig;
use ::shared::Language;

fn resolve(
    import: &str,
    language: Language,
    indexed: &[&str],
    disk: &[(&str, serde_json::Value)],
) -> Option<String> {
    let ctx = project(indexed, disk);
    resolve_from_own_config(
        import,
        "src/a.ts",
        language,
        &ctx,
        &ProjectConfig::default(),
    )
}

#[test]
fn an_undeclared_name_binds_to_an_indexed_project_file() {
    let disk = [(
        "tsconfig.json",
        json!({"compilerOptions": {"baseUrl": "src"}}),
    )];
    assert_eq!(
        resolve("lib/x", Language::Typescript, &["src/lib/x.ts"], &disk).as_deref(),
        Some("src/lib/x.ts")
    );
}

#[test]
fn a_declared_package_binds_only_to_a_declaration_file() {
    let disk = [
        (
            "tsconfig.json",
            json!({"compilerOptions": {"baseUrl": "src"}}),
        ),
        ("package.json", json!({"dependencies": {"lodash": "4"}})),
    ];
    assert_eq!(
        resolve(
            "lodash",
            Language::Typescript,
            &["src/lodash/index.ts"],
            &disk
        ),
        None
    );
    assert_eq!(
        resolve("lodash", Language::Typescript, &["src/lodash.d.ts"], &disk).as_deref(),
        Some("src/lodash.d.ts")
    );
    // JavaScript reads no declaration files.
    assert_eq!(
        resolve("lodash", Language::Javascript, &["src/lodash.d.ts"], &disk),
        None
    );
}

#[test]
fn a_file_only_on_disk_never_binds() {
    let disk = [(
        "tsconfig.json",
        json!({"compilerOptions": {"baseUrl": "src"}}),
    )];
    let mut ctx = project(&[], &disk);
    ctx.add_disk_file("src/lib/x.ts", "");
    let found = resolve_from_own_config(
        "lib/x",
        "src/a.ts",
        Language::Typescript,
        &ctx,
        &ProjectConfig::default(),
    );
    assert_eq!(found, None);
}
