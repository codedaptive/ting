// codechi:test rit
use super::rust_module_path::rust_module_path;
use crate::{ModulePath, NotRead};
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::{FileSourceError, Node};
use std::cell::Cell;

#[test]
fn module_paths_through_files_blocks_and_path_claims() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"my-app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\nmod inl { pub mod deep; }\nmod outer { #[path = \"p.rs\"] mod inner; }\n");
    ctx.add_file("src/a.rs", "pub mod b;\n");
    ctx.add_file("src/a/b.rs", "");
    ctx.add_file("src/inl/deep.rs", "");
    ctx.add_file("src/outer/p.rs", "");
    ctx.add_file("src/main.rs", "mod cli;\n");
    ctx.add_file("src/cli.rs", "");
    ctx.add_file("src/orphan.rs", "");
    let rows: &[(&str, Option<(&str, Option<&str>, Option<&str>)>)] = &[
        ("src/lib.rs", Some(("crate", Some("my_app"), None))),
        ("src/a/b.rs", Some(("crate::a::b", Some("my_app"), Some("src/a.rs")))),
        ("src/inl/deep.rs", Some(("crate::inl::deep", Some("my_app"), Some("src/lib.rs")))),
        ("src/outer/p.rs", Some(("crate::outer::inner", Some("my_app"), Some("src/lib.rs")))),
        ("src/cli.rs", Some(("crate::cli", None, Some("src/main.rs")))),
        ("src/a/new.rs", Some(("crate::a::new", Some("my_app"), Some("src/a.rs")))),
        ("src/orphan.rs", None),
    ];
    for &(file, expected) in rows {
        let got = rust_module_path(file, &ctx).unwrap();
        let got = got.as_ref().map(|m| (m.module_path.as_str(), m.crate_name.as_deref(), m.parent.as_deref()));
        assert_eq!(got, expected, "{file}");
    }
}

#[test]
fn lib_name_sets_the_lib_root_crate_name() {
    for (manifest, expected) in [
        ("[package]\nname = \"axum-core\"\n[lib]\nname = \"other\"\n", "other"),
        ("[package]\nname = \"axum-core\"\n", "axum_core"),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Cargo.toml", manifest);
        ctx.add_file("src/lib.rs", "");
        let path = rust_module_path("src/lib.rs", &ctx).unwrap();
        assert_eq!(path.as_ref().and_then(|m| m.crate_name.as_deref()), Some(expected), "{manifest}");
    }
}

struct OwnerContext<'a> {
    project: &'a MemoryContext,
    refused: &'a str,
    stopped: Cell<bool>,
}

impl ResolutionContext for OwnerContext<'_> {
    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        assert!(!self.stopped.get(), "probe after refusal: {path}");
        if path == self.refused {
            self.stopped.set(true);
            return Err(FileSourceError::Io("owner unread".into()));
        }
        self.project.try_file_exists(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        panic!("infallible probe: {path}")
    }

    fn read_file(&self, path: &str) -> Option<String> {
        assert!(!self.stopped.get(), "read after refusal: {path}");
        self.project.read_file(path)
    }

    fn get_all_files(&self) -> Vec<String> {
        assert!(!self.stopped.get());
        self.project.get_all_files()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.project.is_indexed_file(path)
    }

    fn is_directory(&self, path: &str) -> bool {
        self.project.is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.project.list_directories(path)
    }

    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.project.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.project.get_nodes_by_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.project.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.project.get_node_by_id(id)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.project.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.project.get_unresolved_supertype_names(id)
    }
}

#[test]
fn required_owners_stop_the_walk_but_unrelated_roots_do_not() {
    let mut project = MemoryContext::default();
    project.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    project.add_file("src/lib.rs", "mod a;\n#[path = \"../outside.rs\"] mod shim;\n");
    project.add_file("src/main.rs", "fn main() {}\n");
    project.add_file("src/a.rs", "");
    project.add_file("outside.rs", "");
    let unread = |path: &str| Err(NotRead { path: path.into(), source: FileSourceError::Io("owner unread".into()) });
    let a = ModulePath {
        module_path: "crate::a".into(),
        crate_name: Some("app".into()),
        parent: Some("src/lib.rs".into()),
    };
    let binary = ModulePath { module_path: "crate".into(), crate_name: None, parent: None };
    for (file, refused, expected) in [
        ("src/a.rs", "src/mod.rs", unread("src/mod.rs")),
        ("outside.rs", "src/lib.rs", unread("src/lib.rs")),
        ("src/a.rs", "src/main.rs", Ok(Some(a))),
        ("src/main.rs", "src/lib.rs", Ok(Some(binary))),
    ] {
        let ctx = OwnerContext { project: &project, refused, stopped: Cell::new(false) };
        assert_eq!(rust_module_path(file, &ctx), expected, "{file} refusing {refused}");
    }
}
