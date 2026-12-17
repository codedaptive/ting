// codechi:test rit
//! Python class lookup from a reference file.

use super::python_ref_class;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:405-410: a name an import binds is the imported class, not the file's own `Base`.
#[test]
fn zut_ref_class_import_beats_same_named_local_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pkg/child.py", "from pkg.base import Base\nclass Base: pass\n");
    ctx.add_file("pkg/base.py", "class Base: pass\n");
    ctx.add_node(node("local", NodeKind::Class, "Base", "Base", "pkg/child.py", Language::Python, 2));
    ctx.add_node(node("imported", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    assert_eq!(python_ref_class("Base", "pkg/child.py", &ctx).map(|n| n.id), Some("imported".into()));
}

// Fork name-matcher.ts:405-410: an aliased from-import binds its alias; the file's own `B` is not it.
#[test]
fn zut_ref_class_aliased_from_import_gives_imported_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "from pkg.base import Base as B\nclass B: pass\n");
    ctx.add_file("pkg/base.py", "class Base: pass\n");
    ctx.add_node(node("local", NodeKind::Class, "B", "B", "child.py", Language::Python, 2));
    ctx.add_node(node("imported", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    assert_eq!(python_ref_class("B", "child.py", &ctx).map(|n| n.id), Some("imported".into()));
}

// Fork name-matcher.ts:405-410: an import that finds no class gives none, never the file's own `Base`.
#[test]
fn zut_ref_class_unresolved_import_never_falls_back_to_local() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "from missing import Base\nclass Base: pass\n");
    ctx.add_node(node("local", NodeKind::Class, "Base", "Base", "child.py", Language::Python, 2));
    assert_eq!(python_ref_class("Base", "child.py", &ctx), None);
}

// Fork name-matcher.ts:407-409: two imported classes of one qualified name give none, never the file's own `Base`.
#[test]
fn zut_ref_class_duplicate_imported_qualified_name_never_falls_back() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "from pkg.base import Base\nclass Base: pass\n");
    ctx.add_file("pkg/base.py", "class Base: pass\nclass Base: pass\n");
    ctx.add_node(node("local", NodeKind::Class, "Base", "Base", "child.py", Language::Python, 2));
    ctx.add_node(node("one", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    ctx.add_node(node("two", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 2));
    assert_eq!(python_ref_class("Base", "child.py", &ctx), None);
}

// Fork name-matcher.ts:397-406: `pkg.base.Base` after `import pkg.base` is the class of module `pkg.base`.
#[test]
fn zut_ref_class_plain_dotted_import_resolves_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "import pkg.base\n");
    ctx.add_file("pkg/base.py", "class Base: pass\n");
    ctx.add_file("other/base.py", "class Base: pass\n");
    ctx.add_node(node("imported", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    ctx.add_node(node("elsewhere", NodeKind::Class, "Base", "Base", "other/base.py", Language::Python, 1));
    assert_eq!(python_ref_class("pkg.base.Base", "child.py", &ctx).map(|n| n.id), Some("imported".into()));
}

// Fork name-matcher.ts:397-406: the module spelling is read under its alias too (`import pkg.base as b`).
#[test]
fn zut_ref_class_aliased_module_spelling_resolves_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "import pkg.base as b\n");
    ctx.add_file("pkg/base.py", "class Base: pass\n");
    ctx.add_file("other/base.py", "class Base: pass\n");
    ctx.add_node(node("imported", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    ctx.add_node(node("elsewhere", NodeKind::Class, "Base", "Base", "other/base.py", Language::Python, 1));
    assert_eq!(python_ref_class("pkg.base.Base", "child.py", &ctx).map(|n| n.id), Some("imported".into()));
    assert_eq!(python_ref_class("b.Base", "child.py", &ctx).map(|n| n.id), Some("imported".into()));
}

// Fork name-matcher.ts:401-402: two modules sharing the last segment `base` refuse, though `pkg.base` has `Base`.
#[test]
fn zut_ref_class_plain_dotted_import_refuses_duplicate_last_segment() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("child.py", "import pkg.base\nimport other.base\n");
    ctx.add_file("pkg/base.py", "class Base: pass\n");
    ctx.add_file("other/base.py", "class Other: pass\n");
    ctx.add_node(node("imported", NodeKind::Class, "Base", "Base", "pkg/base.py", Language::Python, 1));
    assert_eq!(python_ref_class("pkg.base.Base", "child.py", &ctx), None);
}

// Fork name-matcher.ts:411-412, same-file branch.
#[test]
fn zut_unique_same_file_class_is_selected() {
    let mut ctx = MemoryContext::default();
    let mut class = node("own", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
    class.end_line = 2;
    ctx.add_node(class);
    let mut other = node("other", NodeKind::Class, "Base", "Base", "b.py", Language::Python, 1);
    other.end_line = 2;
    ctx.add_node(other);
    assert_eq!(python_ref_class("Base", "a.py", &ctx).map(|n| n.id), Some("own".into()));
}

// Fork name-matcher.ts:411-412 requires one same-file class, not an ambiguous or foreign one.
#[test]
fn zut_ambiguous_and_other_file_classes_are_not_selected() {
    let mut ctx = MemoryContext::default();
    for (id, file, line) in [("one", "a.py", 1), ("two", "a.py", 4), ("foreign", "b.py", 1)] {
        let mut class = node(id, NodeKind::Class, "Base", "Base", file, Language::Python, line);
        class.end_line = line + 1;
        ctx.add_node(class);
    }
    assert_eq!(python_ref_class("Base", "a.py", &ctx).map(|n| n.id), None);
    assert_eq!(python_ref_class("Base", "c.py", &ctx).map(|n| n.id), None);
}
