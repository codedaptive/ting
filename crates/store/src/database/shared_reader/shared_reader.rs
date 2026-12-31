use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use super::STORE_READERS;
use crate::{OverlayBase, StoreError};

pub(in crate::database) struct SharedReader {
    pub(super) handles: Vec<Box<dyn OverlayBase>>,
    pub(super) next: AtomicUsize,
}

impl SharedReader {
    pub(super) fn open<T: OverlayBase + 'static>(
        open: impl Fn() -> Result<T, StoreError>,
    ) -> Result<Arc<Self>, StoreError> {
        let mut handles: Vec<Box<dyn OverlayBase>> = Vec::with_capacity(STORE_READERS);
        for _ in 0..STORE_READERS {
            handles.push(Box::new(open()?));
        }
        Ok(Arc::new(Self {
            handles,
            next: AtomicUsize::new(0),
        }))
    }
}
