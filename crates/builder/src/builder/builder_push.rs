use serde::{Deserialize, Serialize};

use super::{BuildProgress, BuilderFreshness};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum BuilderPush {
    Ready {
        pid: u32,
    },
    Freshness {
        state: BuilderFreshness,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Released {
        root: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Queued {
        request: u64,
        #[serde(rename = "jobsAhead")]
        jobs_ahead: u32,
    },
    Progress {
        request: u64,
        progress: BuildProgress,
    },
}
