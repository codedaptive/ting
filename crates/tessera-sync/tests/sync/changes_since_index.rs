//! A status probe of a cold-built index after disk changes, through the public read-only surface.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use ::store_handle::Store;
use ::repo_state_freshness::changes_since_index;
use ::repo_state_freshness::count_changes_since_index;
use ::repo_state_freshness::end_freshness_measurements;
use ::index_build::index_repo;
use ::repo_state_freshness::set_default_measurement_timeout;
use ::repo_state_freshness::ChangesSinceIndexOptions;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::repo_state_freshness::PendingChangeCounts;

use crate::support::{git, temp_tree, write};

/// Both tests end the process's freshness measurements, which would stop the other's measurement in flight.
static MEASUREMENTS: Mutex<()> = Mutex::new(());

mod reader;
mod measurements;

pub(crate) fn cases(cases: &mut crate::Cases) {
    reader::cases(cases);
    measurements::cases(cases);
}
