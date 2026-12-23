//! `refresh_view`: the generation check behind every reader call.

use std::path::Path;

use persistence_kit::RowStore;

use ::shared::file_identity;
use super::load_tier_sets::load_tier_sets;
use super::open_tier_index::open_tier_index;
use super::reader_view::ReaderView;
use crate::search::corpus::base_path::base_path;
use crate::search::corpus::delta_path::delta_path;
use crate::search::corpus::read_search_meta::read_search_meta;

/// How many times a refresh reads again when the sidecar changed while it read. Each extra pass is a sync batch
/// committing mid-read (or a rebuild replacing the base); three in a row means a writer far faster than any builder.
const ATTEMPTS: usize = 3;

/// Bring `view` up to the current generations of the sidecar at `sidecar` (opened as file `identity`, read through
/// `rows`) and return it. Unchanged generations cost one row read; a new delta generation reopens the delta tier and
/// rereads the tier sets; a new base generation opens that base (an unchanged base is kept). The meta row is read
/// again after loading, and the load repeated if a commit landed meanwhile. A commit writes the delta tier just
/// before the meta row, so a reader can still see one batch's delta postings with the previous batch's sets (risk
/// R9: a search racing a sync lags one batch).
///
/// An error when the sidecar was discarded (the file is gone or another file is at its path) or kept changing
/// through every attempt; `view` is then empty.
pub(super) fn refresh_view<'v>(
    sidecar: &Path,
    identity: (u64, u64),
    rows: &dyn RowStore,
    view: &'v mut Option<ReaderView>,
) -> Result<&'v ReaderView, String> {
    if file_identity(sidecar) != Some(identity) {
        *view = None;
        return Err(format!(
            "search sidecar: {} was discarded; open it again",
            sidecar.display()
        ));
    }
    for _ in 0..ATTEMPTS {
        let meta = read_search_meta(rows)?
            .ok_or_else(|| "search sidecar: its corpus is gone".to_string())?;
        let old = view.take();
        let same_base = old
            .as_ref()
            .is_some_and(|v| v.meta.base_generation == meta.base_generation);
        let same_delta = old
            .as_ref()
            .is_some_and(|v| v.meta.delta_generation == meta.delta_generation);
        let old = match old {
            Some(mut current) if same_base && same_delta => {
                // Only the stamp can have changed (`SearchWriter::stamp` outside a batch bumps no generation).
                current.meta = meta;
                return Ok(view.insert(current));
            }
            other => other,
        };
        let kept = old.and_then(|v| v.base).filter(|_| same_base);
        let base = match kept {
            Some(base) => Some(base),
            None if meta.base_generation == 0 => None,
            None => match open_tier_index(&base_path(sidecar, meta.base_generation))? {
                Some(base) => Some(base),
                // A rebuild replaced this base after the meta row was read: read the row again.
                None => continue,
            },
        };
        let delta = open_tier_index(&delta_path(sidecar))?;
        let (delta_live, retired) = load_tier_sets(rows)?;
        let settled = read_search_meta(rows)? == Some(meta);
        let fresh = ReaderView {
            meta,
            base,
            delta,
            delta_live,
            retired,
        };
        if settled {
            return Ok(view.insert(fresh));
        }
        *view = Some(fresh);
    }
    *view = None;
    Err(format!(
        "search sidecar: it changed during each of {ATTEMPTS} reads; try again"
    ))
}
