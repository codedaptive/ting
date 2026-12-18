// codechi:test rit
use super::is_rust_name_in_scope::is_rust_name_in_scope;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
const READS: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_call_reaches_what_a_use_binds_and_the_files_own_items() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "take"), &p.at("take", CALLS, 7, 4), cx));
    assert!(is_rust_name_in_scope(&p.named("src/caller.rs", "local"), &p.at("local", CALLS, 10, 4), cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_private_item_is_out_of_scope_outside_its_module() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let private = p.named("src/util.rs", "private_helper");
    assert!(!is_rust_name_in_scope(&private, &p.at("private_helper", CALLS, 9, 4), cx));
}

/// Fork-wrong, the fork's answer: a renamed `use` (`other as renamed`) leaves `other` in scope.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn fork_a_renamed_uses_original_name_stays_in_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "other"), &p.at("other", CALLS, 8, 4), cx));
}

/// Correct: only the alias is bound, so a bare `other()` names nothing the caller brings in.
#[test]
#[ignore = "fork-wrong: the fork binds a renamed use's original name too"]
fn correct_a_renamed_uses_original_name_is_out_of_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert!(!is_rust_name_in_scope(&p.named("src/util.rs", "other"), &p.at("other", CALLS, 8, 4), cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_variant_is_called_only_through_a_use_of_it_and_never_read_as_a_type() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let fast = p.named("src/models.rs", "Fast");
    assert!(is_rust_name_in_scope(&fast, &p.at("Fast", CALLS, 13, 12), cx));
    assert!(!is_rust_name_in_scope(&fast, &p.at("Fast", READS, 13, 12), cx));
    assert!(!is_rust_name_in_scope(&p.named("src/models.rs", "Slow"), &p.at("Slow", CALLS, 15, 12), cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_through_a_path_is_what_the_path_names() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("other", CALLS, 14, 25);
    assert!(is_rust_name_in_scope(&p.named("src/util.rs", "other"), &r, cx));
    assert!(!is_rust_name_in_scope(&p.named("src/models.rs", "other"), &r, cx));
}

const CONSTS: &str = "src/generated/frame_consts.rs";
const PRIVATE_CONSTS: &str = "src/generated/private_consts.rs";
const ENCODE: &str = "pub fn encode(out: &[u8]) -> u8 {\n    checksum(&out)\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_call_reaches_an_item_of_a_file_the_caller_includes() {
    let p = RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod codec;\npub mod wire;\npub mod plain;\n"),
            (CONSTS, "pub fn checksum(bytes: &[u8]) -> u8 { bytes[0] }\n"),
            (PRIVATE_CONSTS, "fn checksum(bytes: &[u8]) -> u8 { bytes[0] }\n"),
            ("src/codec.rs", &format!("include!(\"generated/frame_consts.rs\");\n{ENCODE}")),
            ("src/wire.rs", &format!("include!(\"generated/private_consts.rs\");\n{ENCODE}")),
            ("src/plain.rs", &format!("pub const ID: u8 = 0;\n{ENCODE}")),
        ]),
    };
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let rows = [
        ("a pub item of an included file", "src/codec.rs", CONSTS, true),
        ("a private item of an included file", "src/wire.rs", PRIVATE_CONSTS, true),
        ("a pub item of a file the caller does not include", "src/plain.rs", CONSTS, false),
    ];
    for (case, file, declared_in, expected) in rows {
        let mut r = uref("encode", "checksum", CALLS, file, Language::Rust, 3);
        r.column = 4;
        assert_eq!(is_rust_name_in_scope(&p.named(declared_in, "checksum"), &r, cx), expected, "{case}");
    }
}
