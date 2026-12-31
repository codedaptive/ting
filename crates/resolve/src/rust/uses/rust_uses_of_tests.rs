// codechi:test rit
use super::rust_uses_of::rust_uses_of;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

fn uses_of(text: &str) -> std::sync::Arc<super::rust_uses::RustUses> {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nexternal = \"1\"\n");
    ctx.add_disk_file("src/a.rs", text);
    let memo = RustMemo::default();
    rust_uses_of("src/a.rs", RustCx { ctx: &ctx, memo: &memo })
}

// fork 4fdda779 name-matcher.ts:9491,9853-9855
#[test]
fn zut_plain_mods_exclude_path_and_inline_modules() {
    let uses = uses_of("mod a;\n#[path = \"x.rs\"] mod b;\nmod c { }\n");
    assert_eq!(uses.plain_mods, ["a".to_string()].into_iter().collect());
}

// fork 4fdda779 name-matcher.ts:9493,9856
#[test]
fn zut_main_recognizes_only_unindented_functions_and_no_main_attributes() {
    for (text, expected) in [
        ("fn main() {}", true),
        ("#![no_main]", true),
        ("    fn main() {}", false),
        ("// fn main(\n", false),
    ] {
        assert_eq!(uses_of(text).main, expected, "{text}");
    }
}

#[test]
fn a_block_use_is_scoped_and_a_commented_one_is_no_use() {
    let text = "use crate::a::take;\n// use crate::wrong::take;\npub fn f() { use crate::b::take; take(); }\n";
    let uses = uses_of(text);
    let takes = &uses.paths["take"];
    assert_eq!(takes.len(), 2);
    assert_eq!(takes[0].scope, None);
    assert!(takes[1].scope.is_some_and(|s| text[s.open..=s.close].starts_with("{ use crate::b")));
    assert_eq!(uses.line_starts, [0, 20, 47, 90]);
}

#[test]
fn inline_modules_dependencies_and_path_modules() {
    let text = "use external::take as consume;\nmod tests {\n    use super::*;\n}\n#[path = \"x.rs\"]\nmod imp;\n";
    let uses = uses_of(text);
    assert!(uses.balanced);
    assert_eq!(uses.blocks[0].name, "tests");
    assert!(uses.external.contains("consume"));
    assert!(uses.paths.contains_key("consume"));
    assert_eq!(uses.glob_paths[0].segs, ["super"]);
    assert!(uses.globs.contains("super"));
    assert!(uses.path_mods.contains("imp"));
}
