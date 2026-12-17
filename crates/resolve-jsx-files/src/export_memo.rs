//! `ExportMemo`: the fork's `exports` map (4fdda779 callback-synthesizer.ts:2590-2592).

use std::cell::RefCell;
use std::collections::HashMap;

use ::shared_model::Node;

/// The component each (module, export) renders, for the whole pass.
pub(crate) type ExportMemo = RefCell<HashMap<(String, String), Option<Node>>>;
