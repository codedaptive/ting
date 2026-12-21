// codechi:test zut
use std::collections::BTreeSet;

use super::rust_crate_graph_of_tests::workspace;
use super::rust_files_reached_by_manifests::rust_files_reached_by_manifests;
use ::resolve_base::module_config::{config_file_entry, ModuleConfigEntries};

#[test]
fn rust_files_reached_by_manifests_cases() {
    let rust_files = [
        "app/src/lib.rs".to_string(),
        "examples/src/main.rs".to_string(),
        "facade/src/lib.rs".to_string(),
        "helper/src/lib.rs".to_string(),
        "types/src/lib.rs".to_string(),
        "scripts/loose.rs".to_string(),
    ];
    let before = workspace();
    let mut after = workspace();
    let mut added_after = workspace();
    for ctx in [&mut after, &mut added_after] {
        ctx.add_disk_file(
            "facade/Cargo.toml",
            "[package]\nname = \"facade\"\nversion = \"2\"\n\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n",
        );
    }
    added_after.add_disk_file(
        "helper/Cargo.toml",
        "[package]\nname = \"helper\"\n[dependencies]\nfacade = { path = \"../facade\" }\n",
    );
    let facade_record = ModuleConfigEntries::from([(
        "facade/Cargo.toml".to_string(),
        config_file_entry(&before, "facade/Cargo.toml"),
    )]);

    let removed_before = workspace();
    let mut removed_after = workspace();
    removed_after.add_disk_file(
        "app/Cargo.toml",
        "[package]\nname = \"app\"\n\n[dev-dependencies]\nhelper.workspace = true\n",
    );
    removed_after.add_disk_file(
        "facade/Cargo.toml",
        "[package]\nname = \"facade\"\nversion = \"2\"\n\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n",
    );
    let removed_record = ModuleConfigEntries::from([(
        "facade/Cargo.toml".to_string(),
        config_file_entry(&removed_before, "facade/Cargo.toml"),
    )]);

    let members_before = workspace();
    let mut members_after = workspace();
    members_after.add_disk_file(
        "Cargo.toml",
        "[workspace]\nmembers = [\"app\", \"facade\", \"helper\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n",
    );
    let members_record = ModuleConfigEntries::from([(
        "Cargo.toml".to_string(),
        config_file_entry(&members_before, "Cargo.toml"),
    )]);

    let mut entered_files = rust_files.to_vec();
    entered_files.push("core/src/lib.rs".to_string());
    let mut entered_before = workspace();
    let mut entered_after = workspace();
    for ctx in [&mut entered_before, &mut entered_after] {
        ctx.add_disk_file("core/Cargo.toml", "[package]\nname = \"core\"\n");
        ctx.add_disk_file(
            "helper/Cargo.toml",
            "[package]\nname = \"helper\"\n[dependencies]\ncore = \"1\"\n",
        );
    }
    entered_after.add_disk_file(
        "Cargo.toml",
        "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\", \"core\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n",
    );
    let entered_record = ModuleConfigEntries::from([(
        "Cargo.toml".to_string(),
        config_file_entry(&entered_before, "Cargo.toml"),
    )]);

    let dependencies_before = workspace();
    let mut dependencies_after = workspace();
    dependencies_after.add_disk_file(
        "Cargo.toml",
        "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\", package = \"helper\" }\n",
    );
    let dependencies_record = ModuleConfigEntries::from([(
        "Cargo.toml".to_string(),
        config_file_entry(&dependencies_before, "Cargo.toml"),
    )]);

    let mut no_crate_before = workspace();
    no_crate_before.add_disk_file("tools/x/Cargo.toml", "[workspace]\n");
    let mut no_crate_after = workspace();
    no_crate_after.add_disk_file("tools/x/Cargo.toml", "[workspace]\nmembers = [\"y\"]\n");
    let new_before = workspace();
    let mut new_after = workspace();
    new_after.add_disk_file("tools/new/Cargo.toml", "[package]\nname = \"new\"\n");
    let no_crate_record = ModuleConfigEntries::from([(
        "tools/x/Cargo.toml".to_string(),
        config_file_entry(&no_crate_before, "tools/x/Cargo.toml"),
    )]);

    let missing_before = workspace();
    let missing_after = workspace();
    let missing_record = ModuleConfigEntries::from([(
        "tools/missing/Cargo.toml".to_string(),
        "0000".to_string(),
    )]);

    let go_before = workspace();
    let go_after = workspace();

    let cases = vec![
        (
            "entering workspace member reaches its new by-name dependent",
            vec!["Cargo.toml".to_string()],
            entered_record,
            entered_before,
            entered_after,
            entered_files.as_slice(),
            BTreeSet::from([
                "core/src/lib.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "facade manifest reaches a dependent only in the after graph",
            vec!["facade/Cargo.toml".to_string()],
            facade_record.clone(),
            workspace(),
            added_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "facade/src/lib.rs".to_string(),
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "readable before text without a record key reaches every Rust file",
            vec!["facade/Cargo.toml".to_string()],
            ModuleConfigEntries::new(),
            workspace(),
            workspace(),
            rust_files.as_slice(),
            BTreeSet::from([
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "facade/src/lib.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "types/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "facade manifest reaches its dependents",
            vec!["facade/Cargo.toml".to_string()],
            facade_record,
            before,
            after,
            rust_files.as_slice(),
            BTreeSet::from([
                "facade/src/lib.rs".to_string(),
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "removed dependency keeps old dependents reached",
            vec!["facade/Cargo.toml".to_string()],
            removed_record,
            removed_before,
            removed_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "facade/src/lib.rs".to_string(),
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "removed workspace member reaches its files",
            vec!["Cargo.toml".to_string()],
            members_record,
            members_before,
            members_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "examples/src/main.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "changed workspace dependency reaches inheritors",
            vec!["Cargo.toml".to_string()],
            dependencies_record,
            dependencies_before,
            dependencies_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "changed manifest outside the graph reaches loose Rust",
            vec!["tools/x/Cargo.toml".to_string()],
            no_crate_record,
            no_crate_before,
            no_crate_after,
            rust_files.as_slice(),
            BTreeSet::from(["scripts/loose.rs".to_string()]),
        ),
        (
            "before text digest mismatch reaches every Rust file",
            vec!["facade/Cargo.toml".to_string()],
            ModuleConfigEntries::from([("facade/Cargo.toml".to_string(), "0000".to_string())]),
            workspace(),
            workspace(),
            rust_files.as_slice(),
            BTreeSet::from([
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "facade/src/lib.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "types/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "new manifest with no before text reaches every Rust file",
            vec!["tools/new/Cargo.toml".to_string()],
            ModuleConfigEntries::new(),
            new_before,
            new_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "facade/src/lib.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "types/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "before text missing but record holds a digest",
            vec!["tools/missing/Cargo.toml".to_string()],
            missing_record,
            missing_before,
            missing_after,
            rust_files.as_slice(),
            BTreeSet::from([
                "app/src/lib.rs".to_string(),
                "examples/src/main.rs".to_string(),
                "facade/src/lib.rs".to_string(),
                "helper/src/lib.rs".to_string(),
                "types/src/lib.rs".to_string(),
                "scripts/loose.rs".to_string(),
            ]),
        ),
        (
            "non-Cargo module configuration is outside Rust reach",
            vec!["go.mod".to_string()],
            ModuleConfigEntries::new(),
            go_before,
            go_after,
            rust_files.as_slice(),
            BTreeSet::new(),
        ),
    ];

    let mut failures = Vec::new();
    for (name, changed, recorded, before, after, files, expected) in cases {
        let actual = rust_files_reached_by_manifests(&changed, &recorded, &before, &after, files);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
