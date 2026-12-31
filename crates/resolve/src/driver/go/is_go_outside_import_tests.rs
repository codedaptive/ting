// codechi:test rit
use super::{is_go_outside_import, GoImport, GoMemo};
use ::resolve_base::context::MemoryContext;

/// Fork 4fdda779, src/resolution/name-matcher.ts:3235-3237.
#[test]
fn relative_import_is_not_outside() {
    let ctx = MemoryContext::default();
    let imp = GoImport { local_name: "x".into(), source: "./x".into() };
    assert!(!is_go_outside_import(&imp, "mux.go", &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3235-3237.
#[test]
fn internal_import_is_not_outside_even_without_a_module_mapping() {
    let ctx = MemoryContext::default();
    let imp = GoImport { local_name: "x".into(), source: "example.org/other/internal/x".into() };
    assert!(!is_go_outside_import(&imp, "mux.go", &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3235-3237.
#[test]
fn project_module_import_is_not_outside() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\n");
    let imp = GoImport { local_name: "store".into(), source: "example.com/project/store".into() };
    assert!(!is_go_outside_import(&imp, "mux.go", &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3235-3237.
#[test]
fn unmapped_standard_library_import_is_outside() {
    let ctx = MemoryContext::default();
    let imp = GoImport { local_name: "http".into(), source: "net/http".into() };
    assert!(is_go_outside_import(&imp, "mux.go", &ctx, &GoMemo::default()));
}
