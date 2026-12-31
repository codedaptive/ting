// codechi:test zit
//! A bare Rust name a `use` binds: the item that `use`'s path names, where the `use` is in scope (a block's own `use`
//! before its module's, a rename `use crate::util::take as consume`, an enum's variant), and nothing when a local (a
//! parameter, a `let`) binds the name there (fork `rust-use-call.test.ts`, cases from PR #2308).
//!
//! Not ported: the second half of "refreshes the exact binding after a source edit and sync" (`cg.sync()`,
//! sync's); its first assertion, before the edit, is.

use std::sync::OnceLock;

use crate::support::e2e::Graph;

const UTIL: &str = "pub struct Buf;
impl Buf { pub fn take(&self) {} }
pub fn outer() {
    fn take() {}
    take();
}
pub fn take() {}
";
const CALLER: &str = "use crate::util::take;
pub fn imported() { take(); }
pub fn shadowed() {
    fn take() {}
    take();
}
pub fn parameter(take: fn()) { take(); }
pub fn destructured((take, _): (fn(), i32)) { take(); }
pub fn type_label(callback: fn(take: i32)) { take(); }
pub fn generic<T: Fn(i32)>(callback: T) { take(); }
pub fn after_binding() {
    take();
    let take = || {};
    take();
}
";
const SCOPED: &str = "pub fn first() {
    use crate::util::take;
    take();
}
pub fn second() {
    use crate::a::take;
    take();
}
";
const OUTER_SHADOW: &str = "fn take() {}
pub fn imported_in_block() {
    use crate::util::take;
    take();
}
pub fn inner_import(take: fn()) {
    {
        use crate::util::take;
        take();
    }
}
pub fn before_binding() {
    use crate::util::take;
    take();
    let take = || {};
}
";

pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nexternal = \"1\"\n"),
    ("src/lib.rs", "pub mod a;\npub mod util;\npub mod caller;\npub mod child;\npub mod method_only;\npub fn root_take() {}\npub enum Root { RootGood(i32) }\n"),
    ("src/a.rs", "pub fn take() {}\npub fn consume() {}\npub fn selected() {}\npub enum Noise { take }\n"),
    ("src/util.rs", UTIL),
    ("src/method_only.rs", "pub struct Buf;\nimpl Buf { pub fn take(&self) {} }\n"),
    ("src/caller.rs", CALLER),
    ("src/alias.rs", "use crate::util::take as consume;\npub fn aliased() { consume(); }\n"),
    ("src/group.rs", "use crate::{util::{take as selected}, a::{take as other}};\npub fn grouped() { selected(); }\npub fn second() { other(); }\n"),
    ("src/child/mod.rs", "use super::util::take;\nuse self::util::take as local_take;\npub fn parent() { take(); }\npub fn child() { local_take(); }\n"),
    ("src/child/util.rs", "pub fn take() {}\n"),
    ("src/scoped.rs", SCOPED),
    ("src/outer_shadow.rs", OUTER_SHADOW),
    ("src/tests_mod.rs", "pub fn tested_helper() {}\n#[cfg(test)]\nmod tests {\n    use super::tested_helper;\n    fn uses() { tested_helper(); }\n}\n"),
    ("src/external.rs", "use external::take as consume;\npub fn external_call() { consume(); }\n"),
    ("src/models.rs", "pub enum E { Good(i32) }\n"),
    ("src/model_decoy.rs", "pub enum E { Real(i32) }\nmod hidden { pub enum E { Good(i32) } }\n"),
    ("src/model_decoy_call.rs", "use crate::model_decoy::E::Good;\npub fn model_decoy() { Good(1); }\n"),
    ("src/variant.rs", "use crate::models::E::Good;\npub fn variant() { Good(1); }\n"),
    ("src/variant_alias.rs", "use crate::models::E::Good as Build;\npub fn alias_variant() { Build(1); }\n"),
    ("src/root_call.rs", "use crate::root_take as consume;\npub fn root_call() { consume(); }\n"),
    ("src/root_variant.rs", "use crate::Root::RootGood;\npub fn root_variant() { RootGood(1); }\n"),
    ("src/same_file.rs", "fn same_take() {}\nuse self::same_take as consume;\npub fn same_file() { consume(); }\n"),
    ("src/inline_reexport.rs", "#[cfg(unix)]\nmod imp { pub fn lone() {} }\npub use imp::*;\nuse self::lone as aliased;\npub fn via_alias() { aliased(); }\npub fn via_path() { crate::inline_reexport::lone(); }\n"),
    ("src/duplicate.rs", "#[cfg(unix)]\npub fn take() {}\n#[cfg(windows)]\npub fn take() {}\n"),
    ("src/duplicate_call.rs", "use crate::duplicate::take;\npub fn duplicate_call() { take(); }\n"),
    ("tests/bad_inline.rs", "mod hidden { mod support { pub mod panic; } }\nuse support::panic::test_panic;\npub fn bad_inline() { test_panic(); }\n"),
    ("tests/support/panic.rs", "pub fn test_panic() {}\n"),
    ("src/sync.rs", "use crate::a::take;\npub fn synced() { take(); }\n"),
    ("src/unicode.rs", "use crate::util::take;\npub fn unicode() { let crab = \"🦀Я\"; take(); }\n"),
    ("src/unicode_scoped.rs", "pub fn unicode_scoped() { let crab = \"🦀Я\"; { use crate::util::take as consume; consume(); } }\n"),
    ("crates/one/Cargo.toml", "[package]\nname = \"one\"\nversion = \"0.1.0\"\n"),
    ("crates/one/src/lib.rs", "pub mod util;\n"),
    ("crates/one/src/util.rs", "pub fn take() {}\npub fn only_in_one() {}\n"),
    ("crates/two/Cargo.toml", "[package]\nname = \"two\"\nversion = \"0.1.0\"\n"),
    ("crates/two/src/lib.rs", "pub mod util;\npub mod caller;\n"),
    ("crates/two/src/util.rs", "pub fn take() {}\n"),
    ("crates/two/src/caller.rs", "use crate::util::take;\nuse one::util::only_in_one;\npub fn workspace_call() { take(); }\npub fn cross_crate() { only_in_one(); }\n"),
];

const TAKE: &str = "function take src/util.rs:7";

fn calls(file: &str, name: &str) -> Vec<String> {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| Graph::index(FILES)).calls_of(file, name)
}

#[test]
fn rit_u3_chooses_the_imported_free_function_among_same_name_methods_and_functions() {
    assert_eq!(calls("src/caller.rs", "imported"), [TAKE]);
}

#[test]
fn rit_follows_an_alias_even_when_no_declaration_carries_its_local_name() {
    assert_eq!(calls("src/alias.rs", "aliased"), [TAKE]);
    assert_eq!(calls("src/group.rs", "grouped"), [TAKE]);
    assert_eq!(
        calls("src/group.rs", "second"),
        ["function take src/a.rs:1"]
    );
}

#[test]
fn rit_u3_anchors_self_and_super_imports_on_the_current_module() {
    assert_eq!(calls("src/child/mod.rs", "parent"), [TAKE]);
    assert_eq!(
        calls("src/child/mod.rs", "child"),
        ["function take src/child/util.rs:1"]
    );
}

#[test]
fn rit_u3_keeps_block_local_imports_in_their_own_scopes() {
    assert_eq!(calls("src/scoped.rs", "first"), [TAKE]);
    assert_eq!(
        calls("src/scoped.rs", "second"),
        ["function take src/a.rs:1"]
    );
}

#[test]
fn rit_does_not_replace_a_local_function_or_parameter_with_an_imported_function() {
    assert_eq!(
        calls("src/caller.rs", "shadowed"),
        ["function shadowed::take src/caller.rs:4"]
    );
    assert!(calls("src/caller.rs", "parameter").is_empty());
    assert!(calls("src/caller.rs", "destructured").is_empty());
}

#[test]
fn rit_u3_non_shadowing_type_labels_generics_and_later_bindings_still_choose_a_free_function() {
    assert_eq!(calls("src/caller.rs", "type_label"), [TAKE]);
    assert_eq!(calls("src/caller.rs", "generic"), [TAKE]);
    assert_eq!(calls("src/caller.rs", "after_binding"), [TAKE]);
}

#[test]
fn rit_u3_lets_a_closer_use_shadow_an_outer_declaration_and_ignores_later_let_bindings() {
    assert_eq!(calls("src/outer_shadow.rs", "imported_in_block"), [TAKE]);
    assert_eq!(calls("src/outer_shadow.rs", "inner_import"), [TAKE]);
    assert_eq!(calls("src/outer_shadow.rs", "before_binding"), [TAKE]);
}

#[test]
fn rit_does_not_guess_a_target_for_an_alias_or_an_enum_variant_it_cannot_follow() {
    assert!(calls("src/external.rs", "external_call").is_empty());
    assert!(calls("src/model_decoy_call.rs", "model_decoy").is_empty());
}

#[test]
fn rit_leaves_an_import_it_cannot_follow_to_the_general_resolution() {
    // Another crate of the workspace, named by its package.
    assert_eq!(
        calls("crates/two/src/caller.rs", "cross_crate"),
        ["function only_in_one crates/one/src/util.rs:2"]
    );
    // A relative path inside an inline module, the usual `mod tests { use super::…; }`.
    assert_eq!(
        calls("src/tests_mod.rs", "uses"),
        ["function tested_helper src/tests_mod.rs:1"]
    );
    assert_eq!(
        calls("tests/bad_inline.rs", "bad_inline"),
        ["function test_panic tests/support/panic.rs:1"]
    );
}

#[test]
fn rit_reaches_an_inline_modules_function_through_the_modules_re_export() {
    assert_eq!(
        calls("src/inline_reexport.rs", "via_alias"),
        ["function lone src/inline_reexport.rs:2"]
    );
    assert_eq!(
        calls("src/inline_reexport.rs", "via_path"),
        ["function lone src/inline_reexport.rs:2"]
    );
}

#[test]
fn rit_u3_takes_the_first_of_two_cfg_variants_of_the_imported_function() {
    assert_eq!(
        calls("src/duplicate_call.rs", "duplicate_call"),
        ["function take src/duplicate.rs:2"]
    );
}

#[test]
fn rit_keeps_a_variant_attached_to_its_imported_enum_including_a_renamed_variant() {
    assert_eq!(
        calls("src/variant.rs", "variant"),
        ["enum_member E::Good src/models.rs:1"]
    );
    assert_eq!(
        calls("src/variant_alias.rs", "alias_variant"),
        ["enum_member E::Good src/models.rs:1"]
    );
    assert_eq!(
        calls("src/root_variant.rs", "root_variant"),
        ["enum_member Root::RootGood src/lib.rs:7"]
    );
}

#[test]
fn rit_binds_crate_root_functions_and_same_file_aliases() {
    assert_eq!(
        calls("src/root_call.rs", "root_call"),
        ["function root_take src/lib.rs:6"]
    );
    assert_eq!(
        calls("src/same_file.rs", "same_file"),
        ["function same_take src/same_file.rs:1"]
    );
}

/// The kernel, like the fork, emits UTF-16 columns, even after multibyte text.
#[test]
fn rit_u3_reads_the_call_column_after_cyrillic_and_emoji_on_the_call_line() {
    assert_eq!(calls("src/unicode.rs", "unicode"), [TAKE]);
}

#[test]
fn rit_reads_a_scoped_alias_after_cyrillic_and_emoji_on_the_call_line() {
    assert_eq!(calls("src/unicode_scoped.rs", "unicode_scoped"), [TAKE]);
}

#[test]
fn rit_resolves_crate_relative_to_the_caller_rather_than_another_package() {
    assert_eq!(
        calls("crates/two/src/caller.rs", "workspace_call"),
        ["function take crates/two/src/util.rs:1"]
    );
}

#[test]
fn rit_binds_the_use_in_scope_before_any_edit() {
    assert_eq!(calls("src/sync.rs", "synced"), ["function take src/a.rs:1"]);
}
