// codechi:test rit
use super::rust_path_decl::RustPathDecl;
use super::rust_path_decls_in::rust_path_decls_in;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

fn decls(file: &str, text: &str) -> Vec<RustPathDecl> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file(file, text);
    let memo = RustMemo::default();
    rust_path_decls_in(file, RustCx { ctx: &ctx, memo: &memo }).as_ref().clone()
}

// fork 4fdda779 name-matcher.ts:10123-10130
#[test]
fn zut_non_rust_or_no_path_returns_empty() {
    assert!(decls("src/a.txt", "#[path = \"x.rs\"] mod x;").is_empty());
    assert!(decls("src/a.rs", "mod x;").is_empty());
}

// fork 4fdda779 name-matcher.ts:10131-10159
#[test]
fn zut_literal_path_records_the_mod_keyword_offset_and_directory() {
    assert_eq!(decls("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;"), vec![RustPathDecl {
        file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()),
    }]);
}

// fork 4fdda779 name-matcher.ts:10133-10140
#[test]
fn zut_cfg_attr_is_unknown_but_plain_path_wins() {
    let cfg = decls("src/lib.rs", "#[cfg_attr(docsrs, path = \"d.rs\")] pub mod de;");
    assert_eq!(cfg.len(), 1);
    assert_eq!((&cfg[0].name, &cfg[0].target), (&"de".to_string(), &None));
    let both = decls("src/lib.rs", "#[cfg_attr(a, path = \"a.rs\")]\n#[path = \"b.rs\"]\nmod m;");
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].target.as_deref(), Some("src/b.rs"));
}

// fork 4fdda779 name-matcher.ts:10133-10140
#[test]
fn zut_farthest_plain_path_wins_over_cfg_attr_and_nearer_plain() {
    for text in [
        "#[path = \"a.rs\"]\n#[cfg_attr(x, path = \"c.rs\")]\nmod m;",
        "#[path = \"a.rs\"]\n#[path = \"b.rs\"]\nmod m;",
    ] {
        let found = decls("src/lib.rs", text);
        assert_eq!(found.len(), 1, "{text}");
        assert_eq!(found[0].target.as_deref(), Some("src/a.rs"), "{text}");
    }
}

// fork 4fdda779 name-matcher.ts:10131
#[test]
fn zut_a_mod_inside_a_comment_is_no_declaration() {
    let found = decls("src/lib.rs", "#[path = \"x.rs\"] /* mod y; */ mod x;");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "x");
    assert_eq!(found[0].target.as_deref(), Some("src/x.rs"));
}

// fork 4fdda779 name-matcher.ts:10154-10158
#[test]
fn zut_escaping_and_absolute_paths_have_no_target() {
    for path in ["../../out.rs", "/abs.rs", "C:/x.rs"] {
        let found = decls("src/lib.rs", &format!("#[path = \"{path}\"] mod m;"));
        assert_eq!(found.len(), 1, "{path}");
        assert_eq!(found[0].target, None, "{path}");
    }
}

// fork 4fdda779 name-matcher.ts:10136-10137
#[test]
fn zut_backslashes_are_normalized() {
    let found = decls("src/lib.rs", r##"#[path = "x\y.rs"] mod m;"##);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].target.as_deref(), Some("src/x/y.rs"));
}

// fork 4fdda779 name-matcher.ts:10105-10106,10131-10142
#[test]
fn zut_restricted_visibility_is_found_and_plain_mod_is_ignored() {
    let found = decls("src/lib.rs", "#[path = \"m.rs\"] pub(crate) mod m;\nmod n;");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "m");
    assert_eq!(found[0].target.as_deref(), Some("src/m.rs"));
}

// fork 4fdda779 name-matcher.ts:10143-10153
#[test]
fn zut_inline_bases_follow_file_kind_and_nested_module_order() {
    for (file, target) in [("src/a.rs", "src/a/inner/p.rs"), ("src/a/mod.rs", "src/a/inner/p.rs"), ("src/lib.rs", "src/inner/p.rs")] {
        let found = decls(file, "mod inner { #[path = \"p.rs\"] mod q; }");
        assert_eq!(found.len(), 1, "{file}");
        assert_eq!(found[0].target.as_deref(), Some(target), "{file}");
    }
    let nested = decls("src/lib.rs", "mod outer { mod inner { #[path = \"p.rs\"] mod q; } }");
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].target.as_deref(), Some("src/outer/inner/p.rs"));
}

// fork 4fdda779 name-matcher.ts:10128-10132
#[test]
fn zut_path_text_in_comment_or_string_does_not_create_a_declaration() {
    assert!(decls("src/lib.rs", "// #[path = \"x.rs\"] mod x;\n").is_empty());
    assert!(decls("src/lib.rs", "const S: &str = \"#[path = \\\"x.rs\\\"] mod x;\";").is_empty());
}
