//! `overlay_currency_of`: read whether a layer is current, marked or stale, without writing.

use crate::overlay_build_key::{FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use graph_data::IndexCompletion;
use store_overlay::LayeredStore;
use store_kit::StoreError;
use graph_api::SyncReads;

/// The currency of `layer`, read from its build mark, its own completion (`LayeredStore::own_completion`), its own
/// commit (`LayeredStore::own_metadata`) and the merged fold key; each read checks the pin first. A stale or missing pin
/// (`StoreError::StaleLayer`: the base's content revision moved, server spec rule 11 "No mixed revisions") is `Stale`.
/// `OVERLAY_BUILD_KEY` reading "1" is `Marked`. A layer whose own last job did not finish or that records none (not
/// `IndexCompletion::Complete`; `Unrecorded` is a layer made before server spec rule 56) is `Stale`, so it is rebuilt.
/// The base's incomplete mark is not a move: a base job cut short that wrote rows moves the pin, and one that wrote
/// none leaves the layer's rows matching it, so the stack's completion (`LayeredStore::completion`) is never read
/// here; it only labels answers `incomplete-index` (rule 56). An empty or absent own `INDEXED_AT_COMMIT_KEY` is
/// `Stale`: the layer writes its own commit with every completed sync and empties it while a build is under way, so an
/// empty one is a build that did not complete; the base's commit is never read here, so a layer with no commit of its
/// own is not taken as current from the base's. A non-empty `FOLD_IN_KEY` (a merged read) is `Stale`: the layer never
/// writes that key, so it is the base's, folding. Else `Current`. This reads only the layer, so callers check the
/// base's claim with `base_claim` (`catch_up_overlay` and the builder's `read_layer_currency` do): the claim refuses an
/// empty base commit, a fold or a moving revision, and callers refuse a base job under way only where they take a new
/// pin. Any other store error is returned. It only reads, so a read-only layer (`LayeredStore::open_reader`) serves.
pub fn overlay_currency_of(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    match read_currency(layer) {
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        answer => answer,
    }
}

/// The currency from the build mark, the layer's own completion, its own commit and the merged fold key; a stale pin is
/// the error the first read returns.
fn read_currency(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    if layer.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1") {
        return Ok(OverlayCurrency::Marked);
    }
    if layer.own_completion()? != IndexCompletion::Complete {
        return Ok(OverlayCurrency::Stale);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let fold = layer.metadata(FOLD_IN_KEY)?.unwrap_or_default();
    if commit.is_empty() || !fold.is_empty() {
        return Ok(OverlayCurrency::Stale);
    }
    Ok(OverlayCurrency::Current)
}

/// What `overlay_currency_of` finds of a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCurrency {
    /// Pinned to the base's current content revision, no build under way, and the base claims a revision with no
    /// fold or unfinished job under way: the stack can answer.
    Current,
    /// A build stopped partway (`OVERLAY_BUILD_KEY` reads "1"): the builder must finish it before the stack answers.
    Marked,
    /// The base moved past the pin, the overlay is unpinned, or the base claims no revision, is folding or has an unfinished job: the
    /// overlay must be rebuilt once the base records a revision.
    Stale,
}
