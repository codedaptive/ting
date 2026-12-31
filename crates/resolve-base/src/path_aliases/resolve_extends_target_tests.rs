// codechi:test rit
//! `extends` targets: relative with and without `.json`, a directory's tsconfig, and node_modules by walking up.

use super::resolve_extends_target::resolve_extends_target;
use crate::test_support::disk_context;
use crate::context::{MemoryContext, ResolutionContext};
use ::shared::Node;
use std::path::PathBuf;
use std::sync::Mutex;

struct RefusingExists(MemoryContext);

impl ResolutionContext for RefusingExists {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.0.get_nodes_in_file(path) }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.0.get_nodes_by_name(name) }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.0.get_nodes_by_qualified_name(name) }
    fn get_node_by_id(&self, id: &str) -> Option<Node> { self.0.get_node_by_id(id) }
    fn get_all_files(&self) -> Vec<String> { self.0.get_all_files() }
    fn is_indexed_file(&self, path: &str) -> bool { self.0.is_indexed_file(path) }
    fn read_file(&self, path: &str) -> Option<String> { self.0.read_file(path) }
    fn file_exists(&self, _: &str) -> bool { false }
    fn is_directory(&self, path: &str) -> bool { self.0.is_directory(path) }
    fn list_directories(&self, path: &str) -> Vec<String> { self.0.list_directories(path) }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.0.get_supertype_nodes(id) }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.0.get_unresolved_supertype_names(id) }
}

#[test]
fn zut_lexical_root_extends_uses_readable_target_when_exists_refuses() {
    let c = RefusingExists(disk_context(&[("../base.json", "{}".into())]));
    assert_eq!(resolve_extends_target(&c, "../base.json", "").as_deref(), Some("../base.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_absolute_root_finds_sibling_json() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("../b.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "/a/b", "").as_deref(), Some("../b.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_absolute_root_does_not_find_dot_json() {
    let c = crate::test_support::DiskFake::new("/a/b", &[(".json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "/a/b", ""), None);
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_absolute_root_keeps_third_candidate() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("tsconfig.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "/a/b", "").as_deref(), Some("tsconfig.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_absolute_root_precedes_third_candidate() {
    let c = crate::test_support::DiskFake::new(
        "/a/b", &[("../b.json", "{}".into()), ("tsconfig.json", "{}".into())], &[],
    );
    assert_eq!(resolve_extends_target(&c, "/a/b", "").as_deref(), Some("../b.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_relative_root_finds_sibling_json() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("../b.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "./", "").as_deref(), Some("../b.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_absolute_ancestor_finds_sibling_json() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("../../a.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "/a", "").as_deref(), Some("../../a.json"));
}

// Fork: path-aliases.ts:159-161.
#[test]
fn zut_extends_middle_probe_named_base_keeps_json_candidate() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("cfg.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "/a/b/cfg", "").as_deref(), Some("cfg.json"));
}

// Fork: path-aliases.ts:167-175.
#[test]
fn zut_extends_middle_probe_package_parent_finds_sibling_json() {
    let c = crate::test_support::DiskFake::new("/a/b", &[("../b.json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "..", "").as_deref(), Some("../b.json"));
}

// Fork: path-aliases.ts:159-161; an empty root keeps the local fallback.
#[test]
fn zut_extends_middle_probe_empty_root_keeps_dot_json_fallback() {
    let c = crate::test_support::DiskFake::new("", &[(".json", "{}".into())], &[]);
    assert_eq!(resolve_extends_target(&c, "./", "").as_deref(), Some(".json"));
}

struct Rooted {
    files: MemoryContext,
    reads: Mutex<Vec<String>>,
}

impl Rooted {
    fn new(files: &[(&str, String)]) -> Self {
        Self { files: disk_context(files), reads: Mutex::new(Vec::new()) }
    }
}

impl ResolutionContext for Rooted {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> { self.files.get_nodes_in_file(path) }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> { self.files.get_nodes_by_name(name) }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> { self.files.get_nodes_by_qualified_name(name) }
    fn get_node_by_id(&self, id: &str) -> Option<Node> { self.files.get_node_by_id(id) }
    fn get_all_files(&self) -> Vec<String> { self.files.get_all_files() }
    fn is_indexed_file(&self, path: &str) -> bool { self.files.is_indexed_file(path) }
    fn read_file(&self, path: &str) -> Option<String> {
        self.reads.lock().unwrap().push(path.to_string());
        self.files.read_file(path)
    }
    fn file_exists(&self, path: &str) -> bool { self.files.file_exists(path) }
    fn is_directory(&self, path: &str) -> bool { self.files.is_directory(path) }
    fn list_directories(&self, path: &str) -> Vec<String> { self.files.list_directories(path) }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> { self.files.get_supertype_nodes(id) }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> { self.files.get_unresolved_supertype_names(id) }
    fn project_root(&self) -> Option<PathBuf> { Some(PathBuf::from("/a/b")) }
}

#[test]
fn zut_parity_extends_finds_package_in_parent_directory() {
    let c = Rooted::new(&[("../node_modules/pkg/tsconfig.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "pkg", "").as_deref(), Some("../node_modules/pkg/tsconfig.json"));
}

#[test]
fn zut_parity_extends_finds_package_at_filesystem_root() {
    let c = Rooted::new(&[("../../node_modules/pkg.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "pkg", "").as_deref(), Some("../../node_modules/pkg.json"));
}

#[test]
fn zut_parity_extends_stops_at_filesystem_root_after_ordered_probes() {
    let c = Rooted::new(&[("../../../node_modules/pkg.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "pkg", ""), None);
    assert_eq!(*c.reads.lock().unwrap(), [
        "node_modules/pkg", "node_modules/pkg.json", "node_modules/pkg/tsconfig.json",
        "../node_modules/pkg", "../node_modules/pkg.json", "../node_modules/pkg/tsconfig.json",
        "../../node_modules/pkg", "../../node_modules/pkg.json", "../../node_modules/pkg/tsconfig.json",
    ]);
}

#[test]
fn zut_parity_extends_absolute_json_outside_root() {
    let c = Rooted::new(&[("../../x/base.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "/x/base.json", "").as_deref(), Some("../../x/base.json"));
}

#[test]
fn zut_parity_extends_absolute_extensionless_outside_root() {
    let c = Rooted::new(&[("../../x/base.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "/x/base", "").as_deref(), Some("../../x/base.json"));
}

#[test]
fn zut_parity_extends_absolute_directory_inside_root() {
    let c = Rooted::new(&[("cfg/tsconfig.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "/a/b/cfg", "").as_deref(), Some("cfg/tsconfig.json"));
}

#[test]
fn zut_parity_extends_absolute_without_project_root_is_none() {
    let c = disk_context(&[("../../x/base.json", "{}".into())]);
    assert_eq!(resolve_extends_target(&c, "/x/base.json", ""), None);
}

fn ctx() -> crate::context::MemoryContext {
    disk_context(&[
        ("base.json", "{}".into()),
        ("shared/tsconfig.json", "{}".into()),
        ("node_modules/@acme/cfg/tsconfig.json", "{}".into()),
        ("node_modules/plain.json", "{}".into()),
        ("apps/web/tsconfig.json", "{}".into()),
    ])
}

#[test]
fn a_relative_target_is_tried_as_written_then_with_json_then_as_a_directory() {
    let c = ctx();
    assert_eq!(
        resolve_extends_target(&c, "./base.json", "").as_deref(),
        Some("base.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "./base", "").as_deref(),
        Some("base.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "./shared", "").as_deref(),
        Some("shared/tsconfig.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "../base", "apps").as_deref(),
        Some("base.json")
    );
    assert_eq!(resolve_extends_target(&c, "./nope", ""), None);
}

#[test]
fn a_package_specifier_is_found_by_walking_up_from_the_config() {
    let c = ctx();
    assert_eq!(
        resolve_extends_target(&c, "@acme/cfg", "apps/web").as_deref(),
        Some("node_modules/@acme/cfg/tsconfig.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "plain", "").as_deref(),
        Some("node_modules/plain.json")
    );
    assert_eq!(resolve_extends_target(&c, "missing-pkg", "apps/web"), None);
}
