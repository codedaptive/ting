// codechi:test rit
use super::re_exports_of::re_exports_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::ReExport;
use ::shared::Language;

// The context's getReExports, 4fdda779 index.ts:1259-1279: parsed in the barrel's own language, a JS-family file
// (any case) as TypeScript whatever language the caller passes.

fn wildcard_sources(found: &[ReExport]) -> Vec<&str> {
    found
        .iter()
        .filter_map(|re| match re {
            ReExport::Wildcard { source } => Some(source.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn js_family_barrel_is_read_as_typescript() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/INDEX.TS", "export * from './a';");
    ctx.add_file("src/index.mjs", "export * from './b';");
    let upper = re_exports_of("src/INDEX.TS", Language::Python, &ctx);
    assert_eq!(wildcard_sources(&upper), vec!["./a"]);
    let module = re_exports_of("src/index.mjs", Language::Python, &ctx);
    assert_eq!(wildcard_sources(&module), vec!["./b"]);
}

#[test]
fn named_re_export() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.ts", "export { default as Card } from './Card';");
    let found = re_exports_of("src/index.ts", Language::Typescript, &ctx);
    assert!(matches!(
        found.as_slice(),
        [ReExport::Named { exported_name, original_name, source }]
            if exported_name == "Card" && original_name == "default" && source == "./Card"
    ));
}

#[test]
fn empty_or_missing_file_has_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.ts", "");
    assert!(re_exports_of("src/index.ts", Language::Typescript, &ctx).is_empty());
    assert!(re_exports_of("src/missing.ts", Language::Typescript, &ctx).is_empty());
}
