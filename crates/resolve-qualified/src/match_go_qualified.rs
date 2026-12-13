//! `match_go_qualified`: a Go reference written through a project import binds the package's exported member.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

use resolve_go_qualifiers::find_go_package_member;
use resolve_go_qualifiers::go_ref_qualification;
use resolve_go_memo::GoMemo;

/// Resolves a Go reference whose package qualifier is one of its file's imports to the exported member that
/// import's project package declares, at 0.9 by import (fork `resolveGoCrossPackageReference`,
/// `src/resolution/import-resolver.ts:4182-4209`). The qualifier is a dotted name's head, or for a bare name the one
/// written before it on its line (`Article` read from `*data.Article`); a call whose head is a shadowing local has
/// none. The member is everything after the first `.` (`a.B.C` looks for `B.C`, which names nothing), or the bare
/// name itself. `None` for any other language, no import qualifier, or no such member in the package's own directory.
pub(crate) fn match_go_qualified(r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<ResolvedRef> {
    if r.language != Language::Go {
        return None;
    }
    let import = go_ref_qualification(r, ctx, go).imported?;
    let name = r.reference_name.as_str();
    let member = name.split_once('.').map_or(name, |(_, rest)| rest);
    let node = find_go_package_member(member, &import, r, ctx, go)?;
    Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import))
}
