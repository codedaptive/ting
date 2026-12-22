use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use ::shared::{Edge, Language};

use super::keyed_memo::KeyedMemo;
use super::overlay_base::OverlayBase;
use super::shadow_cache::ShadowCache;
use crate::database::base::store::Store;

pub struct LayeredStore {
    pub(in crate::database) overlay: Store,
    pub(in crate::database) base: Arc<dyn OverlayBase>,
    pub(in crate::database) depth: u32,
    pub(in crate::database) shadow_cache: Arc<ShadowCache>,
    pub(super) cache_generation: AtomicU64,
    pub(super) hidden_edges_memo: KeyedMemo<Arc<(Vec<Edge>, Vec<Edge>)>>,
    pub(super) parsed_counts_memo: KeyedMemo<Vec<(Language, usize, usize)>>,
    #[cfg(test)]
    pub(in crate::database) shadow_builds: std::sync::atomic::AtomicUsize,
}
