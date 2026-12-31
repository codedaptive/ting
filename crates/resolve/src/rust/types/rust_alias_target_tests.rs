// codechi:test rit
//! Sibling unit tests of `rust_alias_target`: a type alias yields the text it names as written, with its generic parameters
//! apart. An alias of an external type keeps the external text, so a project type of the same name is never what it
//! names (the external-type-alias namesake negative).

use super::rust_alias_target::rust_alias_target;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::disk_context;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

const LIB: &str =
    "pub struct Value;\npub type Json = serde_json::Value;\npub type Res<T> = Result<T, Error>;\n";

fn alias(name: &str, line: u32) -> ::shared::Node {
    node(
        name,
        NodeKind::TypeAlias,
        name,
        name,
        "src/lib.rs",
        Language::Rust,
        line,
    )
}

/// `pub type Json = serde_json::Value;` names the external `serde_json::Value`, not the project's `pub struct Value`
/// on line 1 of the same file: the written target is what the alias says, and it has no generic parameters.
#[test]
fn an_external_alias_names_its_written_target_not_a_project_namesake() {
    let ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let written = rust_alias_target(&alias("Json", 2), cx).expect("the alias's written target");
    assert_eq!(written.text, "serde_json::Value");
    assert_eq!(written.file, "src/lib.rs");
    assert_eq!(written.generics.as_deref().unwrap_or(""), "");
}

/// `pub type Res<T> = Result<T, Error>;` keeps `T` apart from the target text, which is written as the alias gives it.
#[test]
fn a_generic_alias_reports_its_parameters_apart_from_its_target() {
    let ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let written = rust_alias_target(&alias("Res", 3), cx).expect("the alias's written target");
    assert_eq!(written.text, "Result<T, Error>");
    assert_eq!(written.generics.as_deref(), Some("T"));
}

/// An alias the file does not declare has no written target.
#[test]
fn an_alias_the_file_does_not_declare_has_no_target() {
    let ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_alias_target(&alias("Missing", 2), cx).is_none());
}
