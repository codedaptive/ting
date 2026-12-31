// codechi:test rit
use super::python_module_files;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn files(paths: &[&str]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (i, path) in paths.iter().enumerate() {
        ctx.add_file(path, "");
        let name = path.rsplit('/').next().unwrap();
        ctx.add_node(node(&format!("file-{i}"), NodeKind::File, name, name, path, Language::Python, 1));
    }
    ctx
}

// Fork name-matcher.ts:1178-1184: a relative path is anchored at the importing file and matched exactly.
#[test]
fn zut_module_files_relative_parent_is_exact() {
    let ctx = files(&["pkg/x.py", "other/pkg/x.py", "pkg/sub/x.py"]);
    assert_eq!(python_module_files("..x", "pkg/sub/use.py", &ctx), vec!["pkg/x.py"]);
}

// Fork name-matcher.ts:1184-1188: an absolute path matches `.py`, `.pyi` and `/__init__.py` as a path suffix.
#[test]
fn zut_module_files_absolute_matches_all_suffixes_and_extensions() {
    let ctx = files(&["pkg/x.py", "src/pkg/x.pyi", "vendor/pkg/x/__init__.py", "other/x.py"]);
    let mut found = python_module_files("pkg.x", "use.py", &ctx);
    found.sort();
    assert_eq!(found, vec!["pkg/x.py", "src/pkg/x.pyi", "vendor/pkg/x/__init__.py"]);
}

// Fork name-matcher.ts:1176: a path of dots alone names no module.
#[test]
fn zut_module_files_requires_a_module_name() {
    let ctx = files(&["pkg/__init__.py"]);
    assert!(python_module_files("..", "pkg/sub/use.py", &ctx).is_empty());
    // Control: the package by name is found.
    assert_eq!(python_module_files("pkg", "use.py", &ctx), vec!["pkg/__init__.py"]);
}

// Fork name-matcher.ts:1186-1188: module files are found through File nodes only, not the file text.
#[test]
fn zut_module_files_need_a_file_node() {
    let mut ctx = files(&["pkg/x.py"]);
    ctx.add_file("pkg/y.py", "");
    ctx.add_node(node("y-class", NodeKind::Class, "y.py", "y.py", "pkg/y.py", Language::Python, 1));
    assert!(python_module_files("pkg.y", "use.py", &ctx).is_empty());
    assert_eq!(python_module_files("pkg.x", "use.py", &ctx), vec!["pkg/x.py"]);
}
