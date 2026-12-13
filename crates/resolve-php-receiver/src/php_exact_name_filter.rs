//! `php_exact_name_filter`: the candidates a `$this`/`self`/`static`/`parent` PHP call may keep.

use resolve_name_memo::ExactNameMemo;
use resolve_name_memo::ref_line;
use resolve_php::is_php_method_in_scope;
use resolve_php::php_self_receiver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// The PHP branch of the fork's `matchByExactName` filter (`name-matcher.ts:14573`, `14605`): `None` unless `r` was
/// written through `$this`, `self`, `static` or `parent` (`php_self_receiver`), else a predicate that keeps only a
/// method in that call's scope (`is_php_method_in_scope`); every other kind is dropped. Symfony's
/// `parent::__construct()` in `AddUserCommand::__construct`, whose parent is outside the repository, keeps nothing.
/// A PHP reference's line is read through `memo`, once per file per resolver; a line the file lacks gives `None`.
pub(crate) fn php_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if r.language != Language::Php {
        return None;
    }
    let (line, _) = ref_line(r, ctx, memo)?;
    let via = php_self_receiver(r, &line)?;
    Some(Box::new(move |n: &Node| n.kind == NodeKind::Method && is_php_method_in_scope(n, r, via, ctx)))
}
