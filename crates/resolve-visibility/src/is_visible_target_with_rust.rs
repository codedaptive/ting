//! `is_visible_target_with_rust`: cross-file gates observe the resolver's typed-reference marks.

use crate::{is_go_name_visible, is_minified_script, is_test_suite_path, private_is_file_local};
use resolve_base_model::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use resolve_lua::is_lua_local;
use crate::is_objc_file_local_elsewhere;
use resolve_rust_context::rust_file_under;
use resolve_rust_layout::rust_module_dir;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_members::rust_scoped_key;
use resolve_rust_context::RustCx;
use resolve_scope_data::RustMemo;
use resolve_base_model::types::UnresolvedRef;
use shared_files::is_test_path;
use shared_model::Language;
use shared_model::Node;
use shared_model::Visibility;

fn rust_visible(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RustMemo,
) -> bool {
    if candidate.visibility != Some(Visibility::Private) {
        return true;
    }
    if memo
        .typed
        .lock()
        .is_ok_and(|typed| typed.contains(&rust_scoped_key(r)))
        || is_rust_trait_impl_method(candidate, RustCx { ctx, memo })
    {
        return true;
    }
    // A file a `#[path]` claim loads into the module counts as under it (fork 4fdda779 name-matcher.ts:4259).
    rust_file_under(
        &r.file_path,
        &rust_module_dir(&candidate.file_path),
        &candidate.file_path,
        RustCx { ctx, memo },
    )
}

/// Same-file targets pass. Across files, test-suite targets require test callers; minified scripts and
/// language-specific file-local declarations are rejected. Go answers by export and package (`is_go_name_visible`,
/// fork `src/resolution/name-matcher.ts:4251`). Rust admits items not marked private, trait-impl methods,
/// typed-marked targets and private items in a file under their module: below its directory or loaded into it by a
/// `#[path]` claim (`rust_file_under`, fork name-matcher.ts:4259). A Lua or Luau `local` belongs to its chunk
/// (`is_lua_local`, fork :4279-4286: kong's spec helpers' `local it = it` took busted's `it(…)` in every other spec).
/// The fork admits one only as the target of the reference's own `local` alias; here that alias is followed before
/// any name match (`match_lua_bare_call`, which the driver answers with, through no visibility check), and a call it
/// leaves to the name match has no alias target, so the rule is a plain refusal.
pub fn is_visible_target_with_rust(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RustMemo,
    go: &GoMemo,
) -> bool {
    if candidate.file_path == r.file_path {
        return true;
    }
    if is_minified_script(&candidate.file_path, ctx) {
        return false;
    }
    if is_test_suite_path(&candidate.file_path) && !is_test_path(&r.file_path) {
        return false;
    }
    if is_objc_file_local_elsewhere(candidate, r) {
        return false;
    }
    if candidate.language == Language::Go {
        return is_go_name_visible(candidate, r, ctx, go);
    }
    if candidate.language == Language::Rust {
        return rust_visible(candidate, r, ctx, memo);
    }
    if matches!(candidate.language, Language::Lua | Language::Luau) && is_lua_local(candidate, ctx) {
        return false;
    }
    !(private_is_file_local(candidate.language)
        && candidate.visibility == Some(Visibility::Private))
}
