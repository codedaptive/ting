//! `base_claim`: the revision a layer's base settles on, read without writing.

use crate::overlay_error::OverlayError;
use crate::overlay_build_key::FOLD_IN_KEY;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::graph_data::status::INDEX_INCOMPLETE_KEY;
use graph_api::OverlayBase;

/// The base's settled revision (`ClaimedBase`): reads its content revision, then its `INDEXED_AT_COMMIT_KEY`,
/// `FOLD_IN_KEY` and incomplete mark (`INDEX_INCOMPLETE_KEY`), then its content revision again. A commit that is not
/// recorded or is empty, a fold under way, or a content revision that moved between the two reads is
/// `OverlayError::BaseMoving`. The incomplete mark does not refuse: it is returned as `job_under_way`. A job keeps the
/// base's last finished commit until it finishes (server spec rule 56), so the mark, not the commit, says its rows are
/// mid-job; callers refuse a job under way wherever they take a new pin, and keep an existing pin that still equals the
/// base's content revision. A full index answers from its own metadata rows. A base that is itself a layer answers
/// through its merged metadata: its own commit, which is empty while its build is under way, and its own incomplete
/// mark, else its base's, so a layer over a base mid-job reports a job under way too. Store errors are
/// `OverlayError::Store`.
pub fn base_claim(base: &dyn OverlayBase) -> Result<ClaimedBase, OverlayError> {
    let pin = base.content_revision().map_err(|error| OverlayError::Store(error.into()))?;
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).map_err(|error| OverlayError::Store(error.into()))?.unwrap_or_default();
    let fold = base.metadata(FOLD_IN_KEY).map_err(|error| OverlayError::Store(error.into()))?.unwrap_or_default();
    let job_under_way = base.metadata(INDEX_INCOMPLETE_KEY).map_err(|error| OverlayError::Store(error.into()))?.is_some();
    let after = base.content_revision().map_err(|error| OverlayError::Store(error.into()))?;
    if commit.is_empty() || !fold.is_empty() || after != pin {
        return Err(OverlayError::BaseMoving);
    }
    Ok(ClaimedBase { pin, commit, job_under_way })
}

/// A base's settled revision, as `base_claim` read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedBase {
    /// The base's content revision: the pin a layer built now is taken at.
    pub pin: u64,
    /// The base's recorded commit (`INDEXED_AT_COMMIT_KEY`), never empty.
    pub commit: String,
    /// Whether the base's incomplete mark (`INDEX_INCOMPLETE_KEY`) is set: a job is under way on it or was cut short
    /// (server spec rule 56). A caller that takes a new pin refuses such a base; one that keeps an existing pin does
    /// not.
    pub job_under_way: bool,
}
