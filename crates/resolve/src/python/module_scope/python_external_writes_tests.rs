// codechi:test rit
use super::python_external_writes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// The global `conn` of `module` (indexed as a File node) beside `files`.
fn external_fixture(module: &str, files: &[(&str, &str)]) -> (MemoryContext, ::shared::Node) {
    let mut ctx = MemoryContext::default();
    ctx.add_file(module, "conn = None\n");
    ctx.add_node(node("module", NodeKind::File, "settings.py", "settings.py", module, Language::Python, 1));
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    let global = node("global", NodeKind::Variable, "conn", "conn", module, Language::Python, 1);
    (ctx, global)
}

/// Whether `text`, in a production file importing `svc`, leaves the global `name` of `svc.py` unknown.
fn unknown(name: &str, text: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("svc.py", "pass\n");
    ctx.add_node(node("module", NodeKind::File, "svc.py", "svc.py", "svc.py", Language::Python, 1));
    ctx.add_file("other.py", &format!("import svc\n{text}"));
    let global = node("global", NodeKind::Variable, name, name, "svc.py", Language::Python, 1);
    python_external_writes(&global, &ctx).unknown
}

// Fork name-matcher.ts:1274-1275: a production file with no spelling of the global's module is skipped.
#[test]
fn zut_external_production_without_import_is_skipped() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("svc.py", "x = C()\n");
    ctx.add_node(node("module", NodeKind::File, "svc.py", "svc.py", "svc.py", Language::Python, 1));
    ctx.add_file("other.py", "svc.x = make()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "svc.py", Language::Python, 1);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    // Control: the same write after `import svc` makes the type unknown.
    assert!(unknown("x", "svc.x = make()\n"));
}

// Fork name-matcher.ts:1296-1301: `<alias>.<name> = Cls()` adds the type, with the file that wrote it.
#[test]
fn zut_external_from_import_constructor_records_type_and_writer_file() {
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("pkg/setup.py", "from pkg import settings\nsettings.conn = Conn()\n")]);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert_eq!(result.writes.len(), 1);
    assert_eq!(result.writes[0].r#type, "Conn");
    assert_eq!(result.writes[0].file, "pkg/setup.py");
    assert!(result.writers.is_empty());
}

// Fork name-matcher.ts:1280,1296: an annotated target is still the global.
#[test]
fn zut_external_annotated_target_records_constructor() {
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("use.py", "from pkg import settings\nsettings.conn: Conn = Conn()\n")]);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert_eq!(result.writes.iter().map(|w| w.r#type.as_str()).collect::<Vec<_>>(), vec!["Conn"]);
}

// Fork name-matcher.ts:1298: `None` adds nothing and leaves the type known.
#[test]
fn zut_external_none_through_import_is_skipped() {
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("pkg/setup.py", "from pkg import settings\nsettings.conn = None\n")]);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    assert!(result.writers.is_empty());
    // Control: another value through the same spelling is unknown.
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("pkg/setup.py", "from pkg import settings\nsettings.conn = 5\n")]);
    assert!(python_external_writes(&global, &ctx).unknown);
}

// Fork name-matcher.ts:1274-1275: a write through another module's spelling is not this global's.
#[test]
fn zut_external_unrelated_import_does_not_poison_global() {
    let other = ("pkg/other.py", "conn = 0\n");
    let (mut ctx, global) =
        external_fixture("pkg/settings.py", &[("elsewhere.py", "import pkg.other as o\no.conn = 5\n"), other]);
    ctx.add_node(node("other-module", NodeKind::File, "other.py", "other.py", "pkg/other.py", Language::Python, 1));
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    assert!(result.writers.is_empty());
    // Control: the same write through a spelling of the global's module is unknown.
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("elsewhere.py", "import pkg.settings as o\no.conn = 5\n"), other]);
    assert!(python_external_writes(&global, &ctx).unknown);
}

// Fork name-matcher.ts:1280,1295-1300: a spelling two files share may land on the other one: unknown.
#[test]
fn zut_external_ambiguous_module_spelling_is_unknown() {
    let (mut ctx, global) = external_fixture(
        "a/pkg/settings.py",
        &[("use.py", "from pkg import settings\nsettings.conn = Conn()\n"), ("b/pkg/settings.py", "conn = None\n")],
    );
    ctx.add_node(node("other-module", NodeKind::File, "settings.py", "settings.py", "b/pkg/settings.py", Language::Python, 1));
    let result = python_external_writes(&global, &ctx);
    assert!(result.unknown);
    assert!(result.writes.is_empty());
}

// Fork name-matcher.ts:1278-1279: a production receiver is one of the file's spellings of the module.
#[test]
fn zut_external_receiver_must_match_the_import_spelling() {
    let (ctx, global) = external_fixture("pkg/settings.py", &[("use.py", "import pkg.settings as s\nother.conn = 1\n")]);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    // Control: the alias itself is a receiver.
    let (ctx, global) = external_fixture("pkg/settings.py", &[("use.py", "import pkg.settings as s\ns.conn = 1\n")]);
    assert!(python_external_writes(&global, &ctx).unknown);
}

// Fork name-matcher.ts:1195,1207-1209: a plain `import a.b` spells the module `a.b`.
#[test]
fn zut_external_plain_dotted_import_records_constructor() {
    let (ctx, global) =
        external_fixture("pkg/settings.py", &[("use.py", "import pkg.settings\npkg.settings.conn = Conn()\n")]);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert_eq!(result.writes.len(), 1);
    assert_eq!(result.writes[0].r#type, "Conn");
    assert_eq!(result.writes[0].file, "use.py");
}

// Fork name-matcher.ts:1296-1300: another value, several targets, a dynamic or an augmented write is unknown.
#[test]
fn zut_external_other_production_write_is_unknown() {
    for statement in
        ["settings.conn = 5", "settings.conn, other = Conn(), 1", "setattr(settings, 'conn', Conn())", "settings.conn += 1"]
    {
        let text = format!("from pkg import settings\n{statement}\n");
        let (ctx, global) = external_fixture("pkg/settings.py", &[("use.py", &text)]);
        assert!(python_external_writes(&global, &ctx).unknown, "{statement}");
    }
}

// Fork name-matcher.ts:1281: the dynamic write's name is escaped, and matched whole.
#[test]
fn zut_pin_external_dynamic_escapes_names() {
    assert!(!unknown("a.b", "setattr(svc, 'axb', C()) + 'a.b'\n"));
    assert!(unknown("a.b", "setattr(svc, 'a.b', C())\n"));
    assert!(!unknown("other", "setattr(svc, 'a.b', C()) + 'other'\n"));
    assert!(unknown("other", "setattr(svc, 'other', C())\n"));
}

// Fork name-matcher.ts:1282: `__dict__` writes are dynamic, whatever name they spell.
#[test]
fn zut_pin_external_dict_writes_across_names() {
    assert!(unknown("x", "svc.__dict__['x'] = C()\n"));
    assert!(unknown("other", "svc.__dict__.update(\n  {'other': C()})\n"));
    assert!(!unknown("missing", "svc.__dict__['x'] = C()\n"));
}

// Fork name-matcher.ts:1281,1289: `\b` is ASCII, and a statement spans its continuation lines.
#[test]
fn zut_pin_external_dynamic_ascii_boundary_and_multiline() {
    assert!(!unknown("x", "notsetattr(svc, 'x', C())\n"));
    assert!(unknown("x", "ésetattr(\n  svc,\n  'x', C())\n"));
}

// Fork name-matcher.ts:1271-1294: test writers are recorded, rather than changing production types.
#[test]
fn zut_external_test_writer_is_recorded() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("svc.py", "x = C()\n");
    ctx.add_file("tests/test_svc.py", "svc.x = Fake()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "svc.py", Language::Python, 1);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    assert_eq!(result.writers.len(), 1);
    assert!(result.writers.contains("tests/test_svc.py"));
}

// Fork name-matcher.ts:1279-1294: dynamic production writes are unknown too.
#[test]
fn zut_external_production_dynamic_write_is_unknown() {
    for text in ["setattr(svc, 'x', C())", "patch.object(svc, \"x\", C())", "svc.__dict__['x'] = C()"] {
        assert!(unknown("x", text), "{text}");
    }
}
