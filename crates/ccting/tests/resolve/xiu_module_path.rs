// codechi:test rit
//! Public module-path and workspace-unit reads over small in-memory projects.

use ::resolve::{module_path, workspace_unit};
use ::resolve_base::context::{ColdContext, MemoryContext};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct RefusingSource {
    inner: MemoryFileSource,
    refused: Option<PathBuf>,
}

impl FileSource for RefusingSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.inner.read_files(requests, limit)
    }
    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> { self.inner.list_directory(path) }
    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { self.inner.unnamed_paths(path) }
    fn is_dir(&self, path: &Path) -> bool { self.inner.is_dir(path) }
    fn dir_state(&self, path: &Path) -> DirState { self.inner.dir_state(path) }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> { self.inner.canonicalize(path) }
    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        if self.refused.as_deref() == Some(path) {
            Err(FileSourceError::Io("permission denied".into()))
        } else {
            self.inner.metadata(path)
        }
    }
    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> { self.inner.symlink_metadata(path) }
    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> { self.inner.read_link(path) }
}

type ModuleAnswer<'a> = Option<(&'a str, Option<&'a str>, Option<&'a str>)>;

fn project(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    ctx
}

fn check_paths(ctx: &MemoryContext, rows: &[(&str, &str, ModuleAnswer<'_>)]) {
    for &(file, language, expected) in rows {
        let result = module_path(ctx, file, language).unwrap();
        assert_eq!(
            result.as_ref().map(|m| (
                m.module_path.as_str(),
                m.crate_name.as_deref(),
                m.parent.as_deref(),
            )),
            expected,
            "{language}: {file}"
        );
    }
}

fn check_units(ctx: &MemoryContext, rows: &[(&str, Option<&str>)]) {
    for &(file, expected) in rows {
        assert_eq!(workspace_unit(ctx, file).as_deref(), expected, "{file}");
    }
}

#[test]
fn rust_nested_modules_and_unreached_files() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/lib.rs", "pub mod a;\npub mod c;\n"),
        ("src/a.rs", "pub mod b;\n"),
        ("src/a/b.rs", ""),
        ("src/c/mod.rs", ""),
        ("src/orphan.rs", ""),
    ]);
    check_paths(&ctx, &[
        ("src/a/b.rs", "rust", Some(("crate::a::b", Some("my_app"), Some("src/a.rs")))),
        ("src/lib.rs", "rust", Some(("crate", Some("my_app"), None))),
        ("src/c/mod.rs", "rust", Some(("crate::c", Some("my_app"), Some("src/lib.rs")))),
        ("src/orphan.rs", "rust", None),
        ("src/lib.rs", "go", None),
        ("src/lib.rs", "python", None),
    ]);
}

#[test]
fn rust_path_attribute_uses_declaring_parent() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/lib.rs", "#[path = \"impls/real.rs\"] mod shim;\n"),
        ("src/impls/real.rs", ""),
    ]);
    check_paths(&ctx, &[
        ("src/impls/real.rs", "rust", Some(("crate::shim", Some("my_app"), Some("src/lib.rs")))),
    ]);
}

#[test]
fn rust_binary_without_a_library() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/main.rs", "mod cli;\n"),
        ("src/cli.rs", ""),
    ]);
    check_paths(&ctx, &[
        ("src/cli.rs", "rust", Some(("crate::cli", None, Some("src/main.rs")))),
        ("src/main.rs", "rust", Some(("crate", None, None))),
    ]);
}

#[test]
fn rust_binary_and_library_have_distinct_roots() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/lib.rs", "pub mod core;\n"),
        ("src/core.rs", ""),
        ("src/main.rs", "mod cli;\n"),
        ("src/cli.rs", ""),
        ("src/bin/extra.rs", ""),
        ("src/bin/tool/main.rs", "mod x;\n"),
        ("src/bin/tool/x.rs", ""),
    ]);
    check_paths(&ctx, &[
        ("src/cli.rs", "rust", Some(("crate::cli", None, Some("src/main.rs")))),
        ("src/core.rs", "rust", Some(("crate::core", Some("my_app"), Some("src/lib.rs")))),
        ("src/bin/extra.rs", "rust", Some(("crate", None, None))),
        ("src/bin/tool/x.rs", "rust", Some(("crate::x", None, Some("src/bin/tool/main.rs")))),
    ]);
}

#[test]
fn rust_new_files_choose_the_parent_that_would_declare_them() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"my-app\"\n"),
        ("src/lib.rs", "pub mod net;\npub mod store;\n"),
        ("src/store/mod.rs", ""),
    ]);
    check_paths(&ctx, &[
        ("src/net/http.rs", "rust", Some(("crate::net::http", Some("my_app"), Some("src/net.rs")))),
        ("src/fresh.rs", "rust", Some(("crate::fresh", Some("my_app"), Some("src/lib.rs")))),
        ("src/store/page.rs", "rust", Some(("crate::store::page", Some("my_app"), Some("src/store/mod.rs")))),
    ]);
}

#[test]
fn module_path_preserves_source_refusal_for_target_and_owner() {
    let root = Path::new("/p");
    let fixture = FileSourceFixture {
        files: vec![
            ("Cargo.toml".into(), b"[package]\nname = \"my-app\"\n".to_vec()),
            ("src/lib.rs".into(), b"pub mod net;\n".to_vec()),
        ],
        dirs: vec![],
        links: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    for refused in [Some("src/net/http.rs"), Some("src/net.rs"), None] {
        let source = RefusingSource {
            inner: MemoryFileSource::from_fixture(root, &fixture, None, false),
            refused: refused.map(|path| root.join(path)),
        };
        let ctx = ColdContext::with_source(root, &[], &[], &[], &[], Arc::new(source));
        match (refused, module_path(&ctx, "src/net/http.rs", "rust")) {
            (Some(path), Err(error)) => {
                assert_eq!(error.path, path);
                assert_eq!(error.source, FileSourceError::Io("permission denied".into()));
            }
            (None, Ok(Some(module))) => assert_eq!(
                (module.module_path.as_str(), module.crate_name.as_deref(), module.parent.as_deref()),
                ("crate::net::http", Some("my_app"), Some("src/net.rs")),
            ),
            (path, _) => panic!("unexpected module path result for {path:?}"),
        }
    }
}

#[test]
fn python_packages_and_longest_root() {
    let mut ctx = project(&[
        ("pkg/__init__.py", ""),
        ("pkg/mod.py", ""),
        ("pkg/sub/__init__.py", ""),
        ("pkg/sub/leaf.py", ""),
        ("services/api/app/__init__.py", ""),
        ("services/api/app/views.py", ""),
    ]);
    ctx.add_disk_file("services/api/pyproject.toml", "[project]\nname = \"api\"\n");
    check_paths(&ctx, &[
        ("pkg/__init__.py", "python", Some(("pkg", None, None))),
        ("pkg/mod.py", "python", Some(("pkg.mod", None, None))),
        ("pkg/sub/leaf.py", "python", Some(("pkg.sub.leaf", None, None))),
        ("pkg/new_mod.py", "python", Some(("pkg.new_mod", None, None))),
        ("services/api/app/views.py", "python", Some(("app.views", None, None))),
    ]);
}

#[test]
fn cargo_workspace_members_are_units_and_have_module_paths() {
    let ctx = project(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"crates/alpha\", \"crates/beta-core\"]\n"),
        ("crates/alpha/Cargo.toml", "[package]\nname = \"alpha\"\n"),
        ("crates/alpha/src/lib.rs", ""),
        ("crates/beta-core/Cargo.toml", "[package]\nname = \"beta-core\"\n"),
        ("crates/beta-core/src/lib.rs", "pub mod util;\n"),
        ("crates/beta-core/src/util.rs", ""),
    ]);
    check_units(&ctx, &[
        ("crates/alpha/src/lib.rs", Some("crates/alpha")),
        ("crates/beta-core/src/util.rs", Some("crates/beta-core")),
    ]);
    check_paths(&ctx, &[
        ("crates/beta-core/src/util.rs", "rust", Some(("crate::util", Some("beta_core"), Some("crates/beta-core/src/lib.rs")))),
    ]);
}

#[test]
fn cargo_root_package_is_the_empty_unit() {
    let ctx = project(&[
        ("Cargo.toml", "[package]\nname = \"root\"\n"),
        ("src/lib.rs", ""),
    ]);
    check_units(&ctx, &[("src/lib.rs", Some(""))]);
}

#[test]
fn rust_without_a_cargo_package_has_no_unit() {
    let ctx = project(&[("src/x.rs", "")]);
    check_units(&ctx, &[("src/x.rs", None)]);
}

#[test]
fn javascript_workspace_package_is_the_unit() {
    let ctx = project(&[
        ("package.json", "{\"workspaces\": [\"packages/*\"]}"),
        ("packages/ui/package.json", "{\"name\": \"@x/ui\"}"),
        ("packages/ui/src/index.ts", ""),
        ("scripts/build.js", ""),
    ]);
    check_units(&ctx, &[
        ("packages/ui/src/index.ts", Some("packages/ui")),
        ("scripts/build.js", None),
    ]);
}

#[test]
fn pnpm_workspace_package_is_the_unit() {
    let ctx = project(&[
        ("pnpm-workspace.yaml", "packages:\n  - 'packages/*'\n"),
        ("packages/ui/package.json", "{\"name\": \"@x/ui\"}"),
        ("packages/ui/src/index.ts", ""),
    ]);
    check_units(&ctx, &[("packages/ui/src/index.ts", Some("packages/ui"))]);
}

#[test]
fn workspace_unit_picks_the_deepest_folder_regardless_of_language() {
    let cases: &[(&[(&str, &str)], &[(&str, Option<&str>)])] = &[
        (
            &[
                ("Cargo.toml", "[workspace]\nmembers = [\"crates/alpha\"]\n"),
                ("crates/alpha/Cargo.toml", "[package]\nname = \"alpha\"\n"),
                ("crates/alpha/src/lib.rs", ""),
                ("crates/alpha/build/gen.ts", ""),
                ("crates/alpha/README.md", ""),
            ],
            &[
                ("crates/alpha/build/gen.ts", Some("crates/alpha")),
                ("crates/alpha/README.md", Some("crates/alpha")),
            ],
        ),
        (
            &[
                ("package.json", "{\"workspaces\": [\"packages/*\"]}"),
                ("packages/web/package.json", "{\"name\": \"web\"}"),
                ("Cargo.toml", "[workspace]\nmembers = [\"packages/web/native\"]\n"),
                ("packages/web/native/Cargo.toml", "[package]\nname = \"native\"\n"),
                ("packages/web/native/src/lib.rs", ""),
                ("packages/web/src/app.ts", ""),
            ],
            &[
                ("packages/web/native/src/lib.rs", Some("packages/web/native")),
                ("packages/web/src/app.ts", Some("packages/web")),
            ],
        ),
        (
            &[
                ("Cargo.toml", "[workspace]\nmembers = [\"crates/site\"]\n"),
                ("crates/site/Cargo.toml", "[package]\nname = \"site\"\n"),
                ("package.json", "{\"workspaces\": [\"crates/site/frontend\"]}"),
                ("crates/site/frontend/package.json", "{\"name\": \"frontend\"}"),
                ("crates/site/frontend/index.ts", ""),
                ("crates/site/frontend/wasm.rs", ""),
                ("crates/site/src/lib.rs", ""),
            ],
            &[
                ("crates/site/frontend/index.ts", Some("crates/site/frontend")),
                ("crates/site/frontend/wasm.rs", Some("crates/site/frontend")),
                ("crates/site/src/lib.rs", Some("crates/site")),
            ],
        ),
        (
            &[
                ("package.json", "{\"workspaces\": [\"packages/*\"]}"),
                ("packages/web/package.json", "{\"name\": \"web\"}"),
                ("scripts/x.rs", ""),
            ],
            &[("scripts/x.rs", None)],
        ),
    ];
    for &(files, rows) in cases {
        check_units(&project(files), rows);
    }
}
