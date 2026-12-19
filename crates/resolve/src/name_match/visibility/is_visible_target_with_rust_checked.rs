use super::{
    is_go_name_visible::is_go_name_visible, is_minified_script::is_minified_script,
    is_test_suite_path::is_test_suite_path, private_is_file_local::private_is_file_local,
};
use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::name_match::lua::is_lua_local;
use crate::objc::is_objc_file_local_elsewhere;
use crate::rust::modules::rust_file_under;
use crate::rust::modules::rust_module_dir;
use crate::rust::scope::is_rust_trait_impl_method;
use crate::rust::scope::rust_scoped_key;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::is_test_path;
use ::shared::Language;
use ::shared::Node;
use ::shared::Visibility;

fn rust_visible(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RustMemo,
    check_typed: bool,
) -> bool {
    if candidate.visibility != Some(Visibility::Private) {
        return true;
    }
    if (check_typed
        && memo
            .typed
            .lock()
            .is_ok_and(|typed| typed.contains(&rust_scoped_key(r))))
        || is_rust_trait_impl_method(candidate, RustCx { ctx, memo })
    {
        return true;
    }
    rust_file_under(
        &r.file_path,
        &rust_module_dir(&candidate.file_path),
        &candidate.file_path,
        RustCx { ctx, memo },
    )
}

pub(crate) fn is_visible_target_with_rust_checked(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RustMemo,
    go: &GoMemo,
    check_typed: bool,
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
        return rust_visible(candidate, r, ctx, memo, check_typed);
    }
    if matches!(candidate.language, Language::Lua | Language::Luau) && is_lua_local(candidate, ctx) {
        return false;
    }
    !(private_is_file_local(candidate.language)
        && candidate.visibility == Some(Visibility::Private))
}
