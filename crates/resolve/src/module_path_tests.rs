// codechi:test rit
use super::module_path::module_path;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::{FileSourceError, Node};
use crate::{ModulePath, NotRead};

struct MembershipContext {
    refused: Option<&'static str>,
}

impl ResolutionContext for MembershipContext {
    fn get_nodes_in_file(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_nodes_by_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_nodes_by_qualified_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_node_by_id(&self, _: &str) -> Option<Node> {
        None
    }

    fn get_all_files(&self) -> Vec<String> {
        vec!["src/lib.rs".to_string()]
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        path == "src/lib.rs"
    }

    fn read_file(&self, path: &str) -> Option<String> {
        (path == "src/lib.rs").then(|| "pub mod a;\n".to_string())
    }

    fn file_exists(&self, path: &str) -> bool {
        path == "src/lib.rs"
    }

    fn try_file_exists(&self, path: &str) -> Result<bool, FileSourceError> {
        if self.refused == Some(path) {
            Err(FileSourceError::Io("membership refused".to_string()))
        } else {
            Ok(self.file_exists(path))
        }
    }

    fn is_directory(&self, path: &str) -> bool {
        matches!(path, "" | "src" | "src/a")
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        match path {
            "" => vec!["src".to_string()],
            "src" => vec!["a".to_string()],
            _ => Vec::new(),
        }
    }

    fn get_supertype_nodes(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }

    fn get_unresolved_supertype_names(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}

fn hypothetical_module() -> Result<Option<ModulePath>, NotRead> {
    Ok(Some(ModulePath {
        module_path: "crate::a::new".to_string(),
        crate_name: None,
        parent: Some("src/a.rs".to_string()),
    }))
}

#[test]
fn module_path_not_read_target_membership() {
    assert_eq!(module_path(&MembershipContext { refused: None }, "src/a/new.rs", "rust"), hypothetical_module());
    assert_eq!(
        module_path(&MembershipContext { refused: Some("src/a/new.rs") }, "src/a/new.rs", "rust"),
        Err(NotRead { path: "src/a/new.rs".to_string(), source: FileSourceError::Io("membership refused".to_string()) }),
    );
}

#[test]
fn module_path_not_read_required_owner_membership() {
    assert_eq!(module_path(&MembershipContext { refused: None }, "src/a/new.rs", "rust"), hypothetical_module());
    assert_eq!(
        module_path(&MembershipContext { refused: Some("src/a/mod.rs") }, "src/a/new.rs", "rust"),
        Err(NotRead { path: "src/a/mod.rs".to_string(), source: FileSourceError::Io("membership refused".to_string()) }),
    );
}

#[test]
fn language_and_extension_choose_the_reader() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\n");
    ctx.add_file("src/a.rs", "");
    ctx.add_file("pkg/__init__.py", "");
    ctx.add_file("pkg/mod.py", "");
    let rows: &[(&str, &str, Option<(&str, Option<&str>, Option<&str>)>)] = &[
        ("src/a.rs", "rust", Some(("crate::a", Some("app"), Some("src/lib.rs")))),
        ("pkg/mod.py", "python", Some(("pkg.mod", None, None))),
        ("pkg/mod.py", "rust", None),
        ("src/a.rs", "python", None),
        ("src/a.rs", "go", None),
    ];
    for &(file, language, expected) in rows {
        let got = module_path(&ctx, file, language).unwrap();
        let got = got.as_ref().map(|m| (m.module_path.as_str(), m.crate_name.as_deref(), m.parent.as_deref()));
        assert_eq!(got, expected, "{language}: {file}");
    }
}
