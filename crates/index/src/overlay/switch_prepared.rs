use super::failure::failure;
use super::OverlayError;
use crate::{build_beside, SyncResult};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use ::shared::stop_requested;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

enum NotSwitched {
    Kept(Store, SyncResult),
    Failed(OverlayError),
}

pub(super) fn switch_prepared(
    live: Store,
    open_base: &dyn Fn() -> Result<Box<dyn OverlayBase>, StoreError>,
    cancel: Option<&AtomicBool>,
    prepare: impl FnOnce(&Store, &Path) -> Result<(Store, SyncResult), OverlayError>,
) -> Result<(Store, Option<SyncResult>), OverlayError> {
    let path = live.path().to_owned();
    let switched = build_beside(
        &path,
        move |prepared| {
            let (handle, mut result) = prepare(&live, prepared).map_err(NotSwitched::Failed)?;
            if !result.success || result.cancelled || stop_requested(cancel) {
                drop(handle);
                if result.success {
                    result.mark_cancelled();
                }
                return Err(NotSwitched::Kept(live, result));
            }
            handle.close().map_err(|error| NotSwitched::Failed(OverlayError::Store(error)))?;
            drop(live);
            Ok(result)
        },
        |error| NotSwitched::Failed(failure(&path, error)),
    );
    match switched {
        Ok(result) => {
            let layer = LayeredStore::open(&path, open_base().map_err(OverlayError::Store)?)
                .map_err(OverlayError::Store)?;
            Ok((layer.into_store(), Some(result)))
        }
        Err(NotSwitched::Kept(live, result)) => Ok((live, Some(result))),
        Err(NotSwitched::Failed(error)) => Err(error),
    }
}
