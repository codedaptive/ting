// codechi:test zit
use super::dependency_kind::DependencyKind;
use super::rust_manifest_dependencies::rust_manifest_dependencies;

#[test]
fn every_spelling_of_a_dependency_is_read() {
    let toml = "[package]\nname = \"app\"\n\n[dependencies]\nfutures-util = \"0.3\"\nshared = { package = \"shared-types\", path = \"..\\types\" }\n\n[dev-dependencies]\nhelper.workspace = true # inherited\n\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n\n[build-dependencies.cc]\nversion = \"1\"\npath = \"vendor/cc\"\n\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n";
    let deps = rust_manifest_dependencies(toml);
    let got: Vec<(&str, &str, Option<&str>, bool, DependencyKind)> = deps
        .iter()
        .map(|d| (d.key.as_str(), d.pkg.as_str(), d.path.as_deref(), d.workspace, d.kind))
        .collect();
    assert_eq!(
        got,
        [
            ("futures_util", "futures_util", None, false, DependencyKind::Normal),
            ("shared", "shared_types", Some("../types"), false, DependencyKind::Normal),
            ("helper", "helper", None, true, DependencyKind::Dev),
            ("libc", "libc", None, false, DependencyKind::Normal),
            ("cc", "cc", Some("vendor/cc"), false, DependencyKind::Build),
            ("helper", "helper", Some("helper"), false, DependencyKind::Workspace),
        ]
    );
}

#[test]
fn other_tables_name_no_dependencies() {
    assert!(rust_manifest_dependencies("[package]\nname = \"a\"\n[features]\nx = []\n").is_empty());
}

#[test]
fn lib_name_dependency_rename_is_explicit() {
    for (text, expected) in [
        ("[dependencies]\ncore = { path = \"crates/core\", package = \"app-core\" }\n", true),
        ("[dependencies]\nserde = \"1\"\n", false),
        ("[dependencies]\ncore.package = \"app-core\"\n", true),
        ("[dependencies.core]\npackage = \"app-core\"\n", true),
    ] {
        let deps = rust_manifest_dependencies(text);
        assert_eq!(deps.len(), 1, "{text}");
        assert_eq!(deps[0].renamed, expected, "{text}");
    }
}
