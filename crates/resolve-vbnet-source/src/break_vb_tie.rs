//! `break_vb_tie`: the one of several equally good VB.NET guesses a call means.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::same_vb_project::same_vb_project;
use crate::vb_project_of::vb_project_of;

/// The one of `tied`, equally good guesses for `r`, the call means (fork `breakVbTie`, vbnet-receivers.ts:962-988):
/// nodes of one project and one qualified name (case aside) are one guess, its first standing for them (a type's
/// overloads and partial parts); with one such guess left it is the answer. Else the guesses in the call's own file,
/// or with none there those in its VB.NET project, or with none there all of them; one left is the answer. Else the
/// one sharing the most leading directories with the calling file, and `None` when two or more share as many.
pub fn break_vb_tie(tied: Vec<Node>, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut seen: Vec<(Option<String>, String)> = Vec::new();
    let mut distinct: Vec<Node> = Vec::new();
    for n in tied {
        let key = (vb_project_of(&n.file_path, ctx), n.qualified_name.to_lowercase());
        if !seen.contains(&key) {
            seen.push(key);
            distinct.push(n);
        }
    }
    if distinct.len() == 1 {
        return distinct.pop();
    }
    let (mut pool, others): (Vec<Node>, Vec<Node>) = distinct.into_iter().partition(|n| n.file_path == r.file_path);
    if pool.is_empty() {
        let (own, rest): (Vec<Node>, Vec<Node>) =
            others.into_iter().partition(|n| same_vb_project(&n.file_path, &r.file_path, ctx));
        pool = if own.is_empty() { rest } else { own };
    }
    if pool.len() == 1 {
        return pool.pop();
    }
    let best = pool.iter().map(|n| shared_dirs(&r.file_path, &n.file_path)).max()?;
    let mut winners = pool.into_iter().filter(|n| shared_dirs(&r.file_path, &n.file_path) == best);
    let winner = winners.next();
    winners.next().is_none().then_some(winner).flatten()
}

/// How many leading directories two project-relative files share (fork `sharedDirs`, vbnet-receivers.ts:948-955).
fn shared_dirs(a: &str, b: &str) -> usize {
    // `split` yields at least one part, the file name last, so dropping the last leaves the directories.
    let (da, db): (Vec<&str>, Vec<&str>) = (a.split('/').collect(), b.split('/').collect());
    da[..da.len() - 1].iter().zip(&db[..db.len() - 1]).take_while(|(x, y)| x == y).count()
}
