//! Python module references at the import resolver boundary.

use crate::fixtures::project;
use crate::fixtures::python_ref as reference;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, ReferenceKind};

#[test]
fn zut_python_module_import_requires_eligible_ref_and_distinct_file_node() {
    // import-resolver.ts:1160-1164,3971-3985
    let ctx = project(&[("pkg/__init__.py", "from . import X\n"), ("pkg/m.py", ""), ("use.py", "import pkg\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.resolve_python_module_import(&reference("pkg/__init__.py", ".", 1, 0), &ctx).is_none());
    assert!(resolver.resolve_python_module_import(&reference("use.py", "pkg", 1, 0), &ctx).is_none());
    let mut call = reference("pkg/__init__.py", ".m", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolver.resolve_python_module_import(&call, &ctx).is_none());
    let found = resolver.resolve_python_module_import(&reference("pkg/__init__.py", ".m", 1, 0), &ctx).unwrap();
    assert_eq!(found.target_node_id, "pkg/m.py@pkg/m.py:1");
    assert_eq!(found.confidence, 0.9);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

#[test]
fn zut_c8_twelve_module_imports_target_file_nodes() {
    // import-resolver.ts:3971-3985; name-matcher.ts:26035-26048.
    let q = "packages/kits/QueueKit/python";
    let m = "apps/moot-memory-adapter";
    let files = [
        ("packages/kits/QueueKit/python/queuekit/__init__.py", "from .job import (\nfrom .filesystem_backend import X\nfrom .queue import X\n"),
        ("packages/kits/QueueKit/python/queuekit/job.py", ""),
        ("packages/kits/QueueKit/python/queuekit/queue.py", "from .job import X\n"),
        ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", "from .job import X\nfrom .queue import X\n"),
        ("packages/kits/QueueKit/python/tests/test_conformance.py", "from queuekit.job import (\n"),
        ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "from queuekit import (\nfrom queuekit.filesystem_backend import X\n"),
        ("apps/moot-memory-adapter/moot_memory/__init__.py", "from .moot_memory import X\nfrom .moot_memory import Y\n"),
        ("apps/moot-memory-adapter/moot_memory/moot_memory.py", ""),
        ("apps/moot-memory-adapter/tests/test_memory_adapter.py", "from moot_memory import MootMemoryHandler\n"),
    ];
    let mut ctx = project(&files, vec![]);
    ctx.add_disk_file(&format!("{q}/pyproject.toml"), "");
    ctx.add_disk_file(&format!("{m}/pyproject.toml"), "");
    let cases = [
        ("packages/kits/QueueKit/python/queuekit/__init__.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
        ("packages/kits/QueueKit/python/queuekit/__init__.py", ".filesystem_backend", 2, "packages/kits/QueueKit/python/queuekit/filesystem_backend.py"),
        ("packages/kits/QueueKit/python/queuekit/__init__.py", ".queue", 3, "packages/kits/QueueKit/python/queuekit/queue.py"),
        ("packages/kits/QueueKit/python/queuekit/queue.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
        ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", ".job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
        ("packages/kits/QueueKit/python/queuekit/filesystem_backend.py", ".queue", 2, "packages/kits/QueueKit/python/queuekit/queue.py"),
        ("packages/kits/QueueKit/python/tests/test_conformance.py", "queuekit.job", 1, "packages/kits/QueueKit/python/queuekit/job.py"),
        ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "queuekit", 1, "packages/kits/QueueKit/python/queuekit/__init__.py"),
        ("packages/kits/QueueKit/python/tests/test_filesystem_backend.py", "queuekit.filesystem_backend", 2, "packages/kits/QueueKit/python/queuekit/filesystem_backend.py"),
        ("apps/moot-memory-adapter/moot_memory/__init__.py", ".moot_memory", 1, "apps/moot-memory-adapter/moot_memory/moot_memory.py"),
        ("apps/moot-memory-adapter/moot_memory/__init__.py", ".moot_memory", 2, "apps/moot-memory-adapter/moot_memory/moot_memory.py"),
        ("apps/moot-memory-adapter/tests/test_memory_adapter.py", "moot_memory", 1, "apps/moot-memory-adapter/moot_memory/__init__.py"),
    ];
    let resolver = JsImportResolver::new();
    for (file, name, line, target) in cases {
        let found = resolver.resolve_via_import(&reference(file, name, line, 0), &ctx).unwrap_or_else(|| panic!("{file}:{line} {name}"));
        assert_eq!(found.target_node_id, format!("{target}@{target}:1"));
        assert_eq!(found.confidence, 0.9);
        assert_eq!(found.resolved_by, ResolvedBy::Import);
    }
}

#[test]
fn zut_bare_import_targets_package_but_calls_and_stdlib_do_not_resolve() {
    // import-resolver.ts:1322-1327,3928-3936,3971-3985
    let ctx = project(&[("pkg/__init__.py", ""), ("os/path.py", ""), ("use.py", "import pkg\nfrom os.path import join\n")], vec![]);
    let resolver = JsImportResolver::new();
    let found = resolver.resolve_via_import(&reference("use.py", "pkg", 1, 0), &ctx);
    assert_eq!(
        found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)),
        Some(("pkg/__init__.py@pkg/__init__.py:1".to_string(), 0.9, ResolvedBy::Import))
    );
    assert!(resolver.resolve_via_import(&reference("use.py", "os.path", 2, 0), &ctx).is_none());
    let mut call = reference("use.py", "pkg.x", 1, 0);
    call.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(resolver.resolve_via_import(&call, &ctx).is_none());
}
