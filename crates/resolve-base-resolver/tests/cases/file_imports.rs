//! `file_imports` and `file_re_exports`: read once per file, a barrel in its own language.

use resolve_base_resolver::JsImportResolver;
use crate::fixtures::project;
use resolve_base_model::types::ReExport;
use ::shared_model::Language;

#[test]
fn zut_imports_are_read_from_the_file_and_an_unreadable_file_has_none() {
    let ctx = project(&[("a.ts", "import { f } from './b';\n")], vec![]);
    let resolver = JsImportResolver::new();
    let found = resolver.file_imports(&ctx, "a.ts", Language::Typescript);
    let again = resolver.file_imports(&ctx, "a.ts", Language::Typescript);
    assert!(std::rc::Rc::ptr_eq(&found, &again));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].local_name, "f");
    assert!(resolver
        .file_imports(&ctx, "missing.ts", Language::Typescript)
        .is_empty());
}

#[test]
fn barrels_are_read_in_their_own_language() {
    let src = "export { a } from './a';\n";
    let ctx = project(
        &[
            ("lib/index.ts", src),
            ("lib/Index.TS", src),
            ("lib/index.ets", src),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    for file in ["lib/index.ts", "lib/Index.TS", "lib/index.ets"] {
        let found = resolver.file_re_exports(&ctx, file, Language::Svelte);
        assert!(
            matches!(found.first(), Some(ReExport::Named { .. })),
            "{file}"
        );
    }
    let ctx = project(
        &[
            ("pkg/__init__.py", "from .impl import foo\n"),
            ("pkg/Other.PY", "from .impl import foo\n"),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    for file in ["pkg/__init__.py", "pkg/Other.PY"] {
        assert_eq!(
            resolver.file_re_exports(&ctx, file, Language::Typescript).as_ref(),
            &[ReExport::Named {
                exported_name: "foo".into(),
                original_name: "foo".into(),
                source: ".impl".into(),
            }],
            "{file}"
        );
    }
}

/// Fork bug, ported as the fork has it: the re-export memo is keyed by file alone
/// (index.ts:1260-1277 at 4fdda779), so a non-script barrel keeps the first importer's reading.
#[test]
fn zut_fork_bug_a_non_script_barrel_keeps_the_first_importers_reading() {
    let ctx = project(&[("lib/x.vue", "export { a } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(matches!(
        resolver.file_re_exports(&ctx, "lib/x.vue", Language::Typescript).first(),
        Some(ReExport::Named { .. })
    ));
    assert!(matches!(
        resolver.file_re_exports(&ctx, "lib/x.vue", Language::Vue).first(),
        Some(ReExport::Named { .. })
    ));

    let ctx = project(&[("lib/y.svelte", "export { a } from './a';\n")], vec![]);
    let resolver = JsImportResolver::new();
    assert!(resolver.file_re_exports(&ctx, "lib/y.svelte", Language::Svelte).is_empty());
    assert!(resolver.file_re_exports(&ctx, "lib/y.svelte", Language::Typescript).is_empty());
}
