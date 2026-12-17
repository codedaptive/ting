// codechi:test rit
use super::import_mappings_of::import_mappings_of;
use ::resolve_base::context::MemoryContext;
use ::shared::Language;

// The context's getImportMappings, 4fdda779 index.ts:1193-1207: the file's imports, none when it is unreadable or
// empty.

#[test]
fn default_import_of_a_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", "import Page from './Page';");
    let mappings = import_mappings_of("src/a.tsx", Language::Tsx, &ctx);
    assert_eq!(mappings.len(), 1);
    assert_eq!(mappings[0].local_name, "Page");
    assert_eq!(mappings[0].source, "./Page");
    assert!(mappings[0].is_default);
    assert!(!mappings[0].is_namespace);
}

#[test]
fn empty_or_missing_file_has_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/empty.tsx", "");
    assert!(import_mappings_of("src/empty.tsx", Language::Tsx, &ctx).is_empty());
    assert!(import_mappings_of("src/missing.tsx", Language::Tsx, &ctx).is_empty());
}
