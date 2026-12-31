// codechi:test zut
use crate::import_language::import_language;
use ::resolve_base::context::MemoryContext;
use ::shared::Language;

#[test]
fn zut_import_language() {
    for (text, expected) in [
        (
            Some("#!/usr/bin/env python3\nimport os\n"),
            Some(Language::Python),
        ),
        (Some("import os\n"), None),
        (None, None),
    ] {
        let mut ctx = MemoryContext::default();
        if let Some(text) = text {
            ctx.add_file("bin/tool", text);
        }
        assert_eq!(import_language(&ctx, "bin/tool"), expected, "{text:?}");
    }
    assert_eq!(
        import_language(&MemoryContext::default(), "src/a.ts"),
        Some(Language::Typescript)
    );
}
