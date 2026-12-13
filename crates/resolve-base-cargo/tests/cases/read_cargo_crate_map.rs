use resolve_base_cargo::read_cargo_crate_map;
use resolve_base_model::context::MemoryContext;

fn manifests(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, content) in files {
        ctx.add_disk_file(path, content);
    }
    ctx
}

#[test]
fn zut_literal_members_are_mapped_in_manifest_order() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = ['zulu', 'crates/alpha']\n"),
        ("zulu/Cargo.toml", "[package]\nname = 'zulu'\n"),
        ("crates/alpha/Cargo.toml", "[package]\nname = 'alpha'\n"),
    ]);
    assert_eq!(
        read_cargo_crate_map(&ctx),
        [("zulu", "zulu"), ("alpha", "crates/alpha")]
            .map(|(name, dir)| (name.into(), dir.into()))
    );
}

#[test]
fn zut_glob_members_are_mapped_in_listing_order() {
    // MemoryContext lists directories in sorted order.
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = ['crates/*']\n"),
        ("crates/zulu/Cargo.toml", "[package]\nname = 'zulu'\n"),
        ("crates/alpha/Cargo.toml", "[package]\nname = 'alpha'\n"),
    ]);
    assert_eq!(
        read_cargo_crate_map(&ctx),
        [("alpha", "crates/alpha"), ("zulu", "crates/zulu")]
            .map(|(name, dir)| (name.into(), dir.into()))
    );
}

#[test]
fn zut_member_is_keyed_by_its_crate_name_only() {
    for (manifest, expected) in [
        ("[package]\nname = 'my-core'\n", "my_core"),
        ("[package]\nname = 'my-core'\n\n[lib]\nname = 'engine'\n", "engine"),
    ] {
        let ctx = manifests(&[
            ("Cargo.toml", "[workspace]\nmembers = ['core']\n"),
            ("core/Cargo.toml", manifest),
        ]);
        assert_eq!(read_cargo_crate_map(&ctx), [(expected.to_string(), "core".to_string())], "{manifest}");
    }
}

#[test]
fn zut_later_duplicate_replaces_directory_without_moving_its_position() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = ['first', 'middle', 'last']\n"),
        ("first/Cargo.toml", "[package]\nname = 'my-core'\n"),
        ("middle/Cargo.toml", "[package]\nname = 'other'\n"),
        ("last/Cargo.toml", "[package]\nname = 'my-core'\n"),
    ]);
    assert_eq!(
        read_cargo_crate_map(&ctx),
        [("my_core", "last"), ("other", "middle")]
            .map(|(name, dir)| (name.into(), dir.into()))
    );
}

#[test]
fn zut_member_without_package_name_is_skipped() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = ['nameless', 'valid']\n"),
        ("nameless/Cargo.toml", "[package]\nversion = '1'\n"),
        ("valid/Cargo.toml", "[package]\nname = 'valid'\n"),
    ]);
    assert_eq!(
        read_cargo_crate_map(&ctx),
        [("valid".into(), "valid".into())]
    );
}

#[test]
fn zut_member_with_missing_manifest_is_skipped() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = ['missing', 'valid']\n"),
        ("valid/Cargo.toml", "[package]\nname = 'valid'\n"),
    ]);
    assert_eq!(
        read_cargo_crate_map(&ctx),
        [("valid".into(), "valid".into())]
    );
}

#[test]
fn the_workspace_walk_ignores_invalid_members_and_skips_build_and_hidden_directories() {
    assert!(read_cargo_crate_map(&MemoryContext::default()).is_empty());
    let long = "a".repeat(65536);
    let root = format!("[workspace]\nmembers = ['{long}*', '../*', '../shared', '/abs', 'crates/**', 'last']");
    let mut ctx = manifests(&[("Cargo.toml", &root)]);
    for path in ["../shared", "/abs", "crates/target/lib", "crates/.hidden", "crates/a/b/c/d/e/f/g"] {
        ctx.add_disk_file(&format!("{path}/Cargo.toml"), "[package]\nname = 'excluded'");
    }
    for path in ["crates/a", "crates/a/sub", "crates/b", "last"] {
        ctx.add_disk_file(&format!("{path}/Cargo.toml"), &format!("[package]\nname = '{}'", path.rsplit('/').next().unwrap()));
    }
    let names: Vec<_> = read_cargo_crate_map(&ctx).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["a", "sub", "b", "last"]);
}
