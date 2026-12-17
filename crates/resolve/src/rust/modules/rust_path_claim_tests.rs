// codechi:test rit
use super::rust_path_claim::rust_path_claim;
use super::rust_path_decl::RustPathDecl;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

// fork 4fdda779 name-matcher.ts:10299-10307
#[test]
fn zut_one_loader_is_the_claim_and_zero_or_two_are_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;");
    ctx.add_file("src/x/other.rs", "");
    ctx.add_file("tests/a.rs", "#[path = \"common/helper.rs\"] mod helper;");
    ctx.add_file("tests/b.rs", "#[path = \"common/helper.rs\"] mod helper;");
    ctx.add_file("tests/common/helper.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_path_claim("src/x/other.rs", cx), Some(RustPathDecl {
        file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()),
    }));
    assert_eq!(rust_path_claim("src/missing.rs", cx), None);
    assert_eq!(rust_path_claim("tests/common/helper.rs", cx), None);
}

mod integration {
    use super::*;

    // fork 4fdda779 name-matcher.ts:10108-10162,10175-10190,10219-10240,10255-10307
    #[test]
    fn zit_project_claims_distinguish_unique_shared_and_unclaimed_files() {
        let mut ctx = MemoryContext::default();
        for (file, text) in [
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;\nmod scaling;"),
            ("src/x/other.rs", ""),
            ("tests/a.rs", "#[path = \"common/helper.rs\"] mod helper;"),
            ("tests/b.rs", "#[path = \"common/helper.rs\"] mod helper;"),
            ("tests/common/helper.rs", ""),
            ("src/scaling.rs", "#[cfg(test)] #[path = \"../tests/unit/scaling_tests.rs\"] mod tests;"),
            ("tests/unit/scaling_tests.rs", ""),
        ] { ctx.add_file(file, text); }
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        assert_eq!(rust_path_claim("src/x/other.rs", cx), Some(RustPathDecl {
            file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()),
        }));
        assert_eq!(rust_path_claim("tests/unit/scaling_tests.rs", cx), Some(RustPathDecl {
            file: "src/scaling.rs".into(), at: 56, name: "tests".into(), target: Some("tests/unit/scaling_tests.rs".into()),
        }));
        for file in ["src/lib.rs", "src/scaling.rs", "tests/a.rs", "tests/b.rs", "tests/common/helper.rs"] {
            assert_eq!(rust_path_claim(file, cx), None, "{file}");
        }
    }
}
