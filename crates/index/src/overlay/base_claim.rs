use super::claimed_base::ClaimedBase;
use super::overlay_error::OverlayError;
use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::base_chain;
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::OverlayBase;

pub fn base_claim(base: &dyn OverlayBase) -> Result<ClaimedBase, OverlayError> {
    let pin = base.content_revision().map_err(OverlayError::Store)?;
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    if commit.is_empty() {
        return Err(OverlayError::NoRevision);
    }
    let below = match base.metadata(LAYER_BASE_CHAIN_KEY).map_err(OverlayError::Store)? {
        Some(chain) => Some(chain),
        None => base.metadata(BASE_CONTENT_REVISION_KEY).map_err(OverlayError::Store)?,
    };
    Ok(ClaimedBase { pin, chain: base_chain(pin, below.as_deref()), commit })
}
