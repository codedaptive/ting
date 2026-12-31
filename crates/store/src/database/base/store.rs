use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use crate::database::base::connection::Connection;
use crate::database::explore::name_substring_index::NameSubstringIndex;
use crate::database::explore::DominantFileResult;
use crate::database::index_state::LayerOrigin;
use crate::database::overlay::LayeredStore;
use crate::database::synthesis::SynthTouchCache;
use crate::database::wal::wal_heal_thread::WalHealThread;

pub struct Store {
    pub(in crate::database) connection: Mutex<Connection>,
    pub(in crate::database) path: PathBuf,
    pub(in crate::database) writable: bool,
    pub(in crate::database) dominant_file_memo:
        Mutex<Option<(u64, Option<DominantFileResult>)>>,
    pub(in crate::database) name_substring_memo:
        Mutex<Option<(u64, Option<Arc<NameSubstringIndex>>)>>,
    pub(in crate::database) synth_touch_memo: Mutex<Option<(u64, Arc<SynthTouchCache>)>>,
    pub(in crate::database) file_paths_memo: Mutex<Option<(u64, u64, Arc<[String]>)>>,
    pub(in crate::database) memo_generation: AtomicU64,
    pub(in crate::database) busy_timeout_secs: f64,
    pub(in crate::database) wal_heal: WalHealThread,
    pub(in crate::database) layer: Option<Box<LayeredStore>>,
    pub(in crate::database) origin: Mutex<Option<LayerOrigin>>,
}
