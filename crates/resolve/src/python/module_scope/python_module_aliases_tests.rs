// codechi:test rit
use super::python_module_aliases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn fixture(source: &str, paths: &[&str]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.py", source);
    for (i, path) in paths.iter().enumerate() {
        ctx.add_file(path, "conn = None\n");
        let name = path.rsplit('/').next().unwrap_or(path);
        ctx.add_node(node(&format!("file-{i}"), NodeKind::File, name, name, path, Language::Python, 1));
    }
    ctx
}

fn spellings(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}

// Fork name-matcher.ts:1195,1207-1209: `import a.b` binds `a`, so the module is spelled `a.b`.
#[test]
fn zut_module_aliases_plain_dotted_import_uses_full_spelling() {
    let ctx = fixture("import pkg.settings\n", &["pkg/settings.py"]);
    let result = python_module_aliases("use.py", "pkg/settings.py", &ctx);
    assert_eq!(spellings(&result.aliases), vec!["pkg.settings"]);
    assert!(result.ambiguous.is_empty());
}

// Fork name-matcher.ts:1196,1209: `import a.b as c` binds `c`.
#[test]
fn zut_module_aliases_explicit_alias_uses_local_name() {
    let ctx = fixture("import pkg.settings as s\n", &["pkg/settings.py"]);
    let result = python_module_aliases("use.py", "pkg/settings.py", &ctx);
    assert_eq!(spellings(&result.aliases), vec!["s"]);
    assert!(result.ambiguous.is_empty());
}

// Fork name-matcher.ts:1204-1208: the source line tells `import a.b as b` from `import a.b`, and only for this
// module, not a longer dotted name ending in it.
#[test]
fn zut_module_aliases_alias_named_as_last_name_uses_local_name() {
    let ctx = fixture("import pkg.settings as settings\n", &["pkg/settings.py"]);
    assert_eq!(spellings(&python_module_aliases("use.py", "pkg/settings.py", &ctx).aliases), vec!["settings"]);
    let ctx = fixture("import pkg.settings\nimport other.pkg.settings as settings\n", &["pkg/settings.py"]);
    assert_eq!(spellings(&python_module_aliases("use.py", "pkg/settings.py", &ctx).aliases), vec!["pkg.settings"]);
}

// Fork name-matcher.ts:1209,1225-1226: `from a import b` names module `a.b`, spelled `b`.
#[test]
fn zut_module_aliases_from_import_uses_imported_name() {
    let ctx = fixture("from pkg import settings\n", &["pkg/settings.py"]);
    let result = python_module_aliases("use.py", "pkg/settings.py", &ctx);
    assert_eq!(spellings(&result.aliases), vec!["settings"]);
    assert!(result.ambiguous.is_empty());
}

// Fork name-matcher.ts:1209: an import two files share the dotted tail of is ambiguous.
#[test]
fn zut_module_aliases_shared_suffix_is_ambiguous() {
    let ctx = fixture("from pkg import settings\n", &["a/pkg/settings.py", "b/pkg/settings.py"]);
    let result = python_module_aliases("use.py", "a/pkg/settings.py", &ctx);
    assert!(result.aliases.is_empty());
    assert_eq!(spellings(&result.ambiguous), vec!["settings"]);
}

// Fork name-matcher.ts:1203: an import of another module is no spelling of this one.
#[test]
fn zut_module_aliases_unrelated_import_has_no_spelling() {
    let ctx = fixture("import pkg.other as s\n", &["pkg/settings.py", "pkg/other.py"]);
    let result = python_module_aliases("use.py", "pkg/settings.py", &ctx);
    assert!(result.aliases.is_empty());
    assert!(result.ambiguous.is_empty());
    // Control: the same import spells the module it names.
    assert_eq!(spellings(&python_module_aliases("use.py", "pkg/other.py", &ctx).aliases), vec!["s"]);
}
