use super::job_deadline_limit::JobDeadline;
use super::BuilderTimings;
use crate::JobKind;

pub(super) fn job_deadline(kind: JobKind, timings: &BuilderTimings) -> JobDeadline {
    match kind {
        JobKind::ColdBuild | JobKind::BuildRootGraph => JobDeadline {
            limit: timings.cold_build_deadline,
            setting: "CCTING_COLD_BUILD_DEADLINE_MS",
        },
        JobKind::Sync | JobKind::WatchSync => JobDeadline {
            limit: timings.sync_deadline,
            setting: "CCTING_SYNC_DEADLINE_MS",
        },
        _ => JobDeadline {
            limit: timings.catch_up_deadline,
            setting: "CCTING_CATCH_UP_DEADLINE_MS",
        },
    }
}
