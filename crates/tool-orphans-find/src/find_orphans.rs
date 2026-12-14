//! `find_orphans`: the symbols a diff added that nothing in the index uses (fork orphans.ts `findOrphans`; the
//! rules are that file's header).

use super::added_symbols::added_symbols;
use super::classify::classify;
use super::mention_check::mention_check;
use tool_orphans_graph::prepare_run;
use tool_orphans_graph::RunState;
use tool_orphans_model::span_lines;
use super::unresolved_check::unresolved_check;
use tool_orphans_model::{OrphansError, OrphansIo, OrphansStore};
use tool_orphans_report::{Excluded, OrphanEntry, OrphansReport};
use std::cmp::Ordering;
use tool_support_diff::ChangedFile;

/// The orphan report for `changed`: the added candidates, each excluded (test, entry, implementation, constructor),
/// used, guessed (its counted uses all guesses, a failed reference names it, or a text line mentions it outside its
/// own span) or orphaned, both lists sorted by path, declaration line and id. The index is read through `store`; file
/// texts, pre-images and the text-mention search through `io`. Rust and Swift files are parsed (once each, cached)
/// only for a language with an added symbol. A failed store read is `Store`; a search that cannot run is `Search`; a
/// name the text-mention check cannot settle is `MentionSearchIncomplete`.
pub fn find_orphans(
    store: &dyn OrphansStore,
    changed: &[ChangedFile],
    io: &dyn OrphansIo,
) -> Result<OrphansReport, OrphansError> {
    let (raw, pre_image_unread) = added_symbols(store, changed, io)?;
    let mut st = RunState::new(store, io);
    let ids: Vec<_> = raw.into_iter().map(|n| n.id).collect();
    let selected = tool_orphans_graph::cached_nodes(&mut st, &ids)?;
    let added = prepare_run(&mut st, selected)?;
    let mut report = OrphansReport {
        added: added.len(),
        orphans: Vec::new(),
        guessed: Vec::new(),
        excluded: Excluded { test: 0, implementation: 0, constructor: 0, entry: 0 },
        pre_image_unread,
        search_unread: 0,
        unresolved_refs: 0,
    };
    let suspects = classify(&mut st, &added, &mut report)?;
    let left = unresolved_check(&mut st, suspects, &mut report)?;
    mention_check(&mut st, left, &mut report)?;
    report.orphans.sort_by(by_position);
    report.guessed.sort_by(|a, b| by_position(&a.entry, &b.entry));
    Ok(report)
}

fn by_position(a: &OrphanEntry, b: &OrphanEntry) -> Ordering {
    a.path.cmp(&b.path).then(span_lines(&a.span).0.cmp(&span_lines(&b.span).0)).then_with(|| a.id.cmp(&b.id))
}
