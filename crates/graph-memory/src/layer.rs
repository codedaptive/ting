use crate::{MemoryGraph, Result};
use graph_api::IndexLayer;
use graph_data::LayerId;
use std::sync::atomic::{AtomicU64, Ordering};

impl Default for MemoryGraph {
    fn default() -> Self {
        Self::with_resolution_capacity(usize::MAX)
    }
}

impl MemoryGraph {
    /// Limit the number of distinct edges a resolution transaction may add.
    pub fn with_resolution_capacity(resolution_capacity: usize) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = LayerId::new(format!("memory/{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        Self { id, base: None, resolution_capacity, rows: Default::default() }
    }
}

impl IndexLayer for MemoryGraph {
    fn layer_id(&self) -> LayerId {
        self.id.clone()
    }

    fn revision(&self) -> Result<u64> {
        self.check_pin()?;
        Ok(self.rows().revision)
    }

    fn content_revision(&self) -> Result<u64> {
        self.check_pin()?;
        Ok(self.rows().content)
    }

    fn last_indexed_at(&self) -> Result<Option<i64>> {
        self.check_pin()?;
        Ok(self.rows().files.values().map(|f| f.indexed_at).max())
    }
}
