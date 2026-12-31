// codechi:test zit
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ::resolve::rust::rust_files_reached_by_manifests;
use ::resolve_base::context::ColdContext;
use ::resolve_base::module_config::{config_file_entry, ModuleConfigEntries};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::current_dir().unwrap().join(format!(
            ".rust-manifest-reach-{}-{id}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn rust_files_reached_by_manifests_on_disk() {
    let root = "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n";
    let root_changed = "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\", package = \"helper\" }\n";
    let app = "[package]\nname = \"app\"\n\n[dependencies]\nfacade = { path = \"../facade\" }\n\n[dev-dependencies]\nhelper.workspace = true\n";
    let app_without_facade = "[package]\nname = \"app\"\n\n[dev-dependencies]\nhelper.workspace = true\n";
    let facade = "[package]\nname = \"facade\"\n\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n";
    let facade_changed = "[package]\nname = \"facade\"\nversion = \"2\"\n\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n";
    let files = [
        ("Cargo.toml", root),
        ("app/Cargo.toml", app),
        ("examples/Cargo.toml", "[package]\nname = \"examples\"\n\n[dependencies]\napp = { path = \"../app\" }\n"),
        ("facade/Cargo.toml", facade),
        ("helper/Cargo.toml", "[package]\nname = \"helper\"\n"),
        ("types/Cargo.toml", "[package]\nname = \"shared-types\"\n"),
        ("app/src/lib.rs", ""),
        ("examples/src/main.rs", ""),
        ("facade/src/lib.rs", ""),
        ("helper/src/lib.rs", ""),
        ("types/src/lib.rs", ""),
        ("scripts/loose.rs", ""),
    ];
    let rust_files: Vec<String> = [
        "app/src/lib.rs",
        "examples/src/main.rs",
        "facade/src/lib.rs",
        "helper/src/lib.rs",
        "types/src/lib.rs",
        "scripts/loose.rs",
    ].into_iter().map(String::from).collect();
    let cases = [
        (
            "inside facade closure is reached",
            "facade/Cargo.toml",
            vec![("facade/Cargo.toml", facade_changed)],
            false,
            BTreeSet::from(["facade/src/lib.rs", "app/src/lib.rs", "examples/src/main.rs", "scripts/loose.rs"]),
        ),
        (
            "outside helper closure is not reached",
            "helper/Cargo.toml",
            vec![("helper/Cargo.toml", "[package]\nname = \"helper\"\nversion = \"2\"\n")],
            false,
            BTreeSet::from(["helper/src/lib.rs", "scripts/loose.rs"]),
        ),
        (
            "removed dependency retains before dependents",
            "facade/Cargo.toml",
            vec![("facade/Cargo.toml", facade_changed), ("app/Cargo.toml", app_without_facade)],
            false,
            BTreeSet::from(["facade/src/lib.rs", "app/src/lib.rs", "examples/src/main.rs", "scripts/loose.rs"]),
        ),
        (
            "workspace dependency edit reaches inheritors and dependents only",
            "Cargo.toml",
            vec![("Cargo.toml", root_changed)],
            false,
            BTreeSet::from(["app/src/lib.rs", "examples/src/main.rs", "scripts/loose.rs"]),
        ),
        (
            "recorded digest mismatch reaches all Rust files",
            "facade/Cargo.toml",
            vec![("facade/Cargo.toml", facade_changed)],
            true,
            BTreeSet::from(["app/src/lib.rs", "examples/src/main.rs", "facade/src/lib.rs", "helper/src/lib.rs", "types/src/lib.rs", "scripts/loose.rs"]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, changed, edits, mismatch, expected) in cases {
        let before_dir = TempDir::new();
        let after_dir = TempDir::new();
        for dir in [&before_dir, &after_dir] {
            for (path, content) in files {
                let full = dir.0.join(path);
                std::fs::create_dir_all(full.parent().unwrap()).unwrap();
                std::fs::write(full, content).unwrap();
            }
        }
        for (path, content) in edits {
            std::fs::write(after_dir.0.join(path), content).unwrap();
        }
        let before = ColdContext::new(&before_dir.0, &[], &[], &[], &[]);
        let after = ColdContext::new(&after_dir.0, &[], &[], &[], &[]);
        let recorded = ModuleConfigEntries::from([(
            changed.to_string(),
            if mismatch { "0000".to_string() } else { config_file_entry(&before, changed) },
        )]);
        let actual = rust_files_reached_by_manifests(
            &[changed.to_string()], &recorded, &before, &after, &rust_files,
        );
        let expected: BTreeSet<String> = expected.into_iter().map(String::from).collect();
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
