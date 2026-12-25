use super::{OverlayError, REQUIRED_CHAIN_KEY};
use crate::IndexOptions;
use ::repo_state::RequiredChain;
use ::store::{Store, StoreBatch};

pub(super) fn finish_layer(
    handle: &Store,
    options: &IndexOptions,
    metadata: &[(&str, &str)],
    removed: &[&str],
    stamp: i64,
) -> Result<(), OverlayError> {
    let chain = options.required_chain.as_ref().map(RequiredChain::to_record);
    let mut metadata = metadata.to_vec();
    metadata.extend(chain.as_deref().map(|chain| (REQUIRED_CHAIN_KEY, chain)));
    match &options.identity {
        Some(record) => handle.finish_index_job_recording(&StoreBatch::default(), &metadata, removed, record, stamp),
        None => handle.finish_index_job_removing(&StoreBatch::default(), &metadata, removed, stamp),
    }
    .map_err(OverlayError::Store)?;
    Ok(())
}
