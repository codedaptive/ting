use index_data::IndexResult;
use serde::{Deserialize, Serialize};

/// How an `init` ended, tagged by `outcome`: the root already had an index (`alreadyInitialized`, its canonical
/// `root`), or it was built now (`built`, the build's `IndexResult`, which may report a build that did not succeed,
/// with `schemalessRebuilt`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "", tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum InitAnswer<R = ()> {
    AlreadyInitialized {
        root: String,
    },
    Built {
        build: IndexResult<R>,
        /// True when init discarded a database file left without its schema (`has_schemaless_db`) before this build;
        /// the caller can print the fork's warning from it. An answer without it reads as false.
        #[serde(default)]
        schemaless_rebuilt: bool,
    },
}
