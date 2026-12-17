// codechi:test rit
use super::rust_path_decl::RustPathDecl;
use super::rust_path_loads::rust_path_loads;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

// fork 4fdda779 name-matcher.ts:10175-10190
#[test]
fn zut_loads_group_all_known_targets_and_omit_unknown_targets() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/a.rs", "#[path = \"common/helper.rs\"] mod helper;");
    ctx.add_file("tests/b.rs", "#[path = \"common/helper.rs\"] mod helper;");
    ctx.add_file("src/lib.rs", "#[cfg_attr(a, path = \"d.rs\")] mod d;");
    let memo = RustMemo::default();
    let loads = rust_path_loads(RustCx { ctx: &ctx, memo: &memo });
    assert_eq!(loads.len(), 1);
    assert_eq!(loads["tests/common/helper.rs"], vec![
        RustPathDecl { file: "tests/a.rs".into(), at: 29, name: "helper".into(), target: Some("tests/common/helper.rs".into()) },
        RustPathDecl { file: "tests/b.rs".into(), at: 29, name: "helper".into(), target: Some("tests/common/helper.rs".into()) },
    ]);
}
