use builder_holds::ServiceShared;
use builder_protocol::{BuilderPush, BuilderToServer};
use index_types::{IndexResult, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use std::time::{Duration, Instant};
use store_kit::StoreError;
use watch_sync_errors::{classify_store_error, WatchSyncError};

/// The last pushed report's phase, its whole percent (`current * 100 / total`, floored; `None` until a report with a
/// `total` is pushed in that phase), when the last report was pushed, and whether a pulse was pushed yet in this
/// build. One per build, starting empty: the first report of a build is always kept.
#[derive(Debug, Default)]
pub(crate) struct ProgressThinning {
    pub(crate) phase: Option<IndexPhase>,
    pub(crate) percent: Option<usize>,
    pub(crate) pushed_at: Option<Instant>,
    pub(crate) pulsed: bool,
}

/// The longest a build goes without pushing a report while it is reporting. The CLI's liveness watchdog
/// (cli-index with_command_supervision.rs:50-55) counts a report as life and kills the command after its timeout, 60 s
/// by default, polled at a fifth of it clamped to 50 ms..2 s; one report a second keeps it fed at a wire cost of one
/// line a second.
const PULSE_INTERVAL: Duration = Duration::from_secs(1);

impl ProgressThinning {
    /// Whether `report`, made at `now`, is pushed, updating what was last pushed when it is. Kept: a report whose phase
    /// differs from the last pushed one (its percent starts again); with a `total`, one whose whole percent differs
    /// from the last pushed one in this phase, or the last item (`current == total`); a scanning count (`total` 0)
    /// at 1 and at every 1000; the build's first pulse (`total` and `current` 0, in the phase already pushed); and any
    /// report at least `PULSE_INTERVAL` after the last pushed one, which renders nothing new but keeps the caller's
    /// watchdog fed while a percent takes long. Everything else is dropped.
    ///
    /// This keeps every line the CLI renders: its verbose progress (cli-index verbose_progress.rs) prints on a phase
    /// change, on a 5-point step from the last printed percent or the last item, and "N files found" at 1 and every
    /// 1000; its phase line (phase_line.rs) prints on a phase change. Each of those reports is kept here.
    pub(crate) fn keep(&mut self, report: &IndexProgress, now: Instant) -> bool {
        let percent = (report.total > 0).then(|| report.current * 100 / report.total);
        let pulse = report.total == 0 && report.current == 0;
        let new_phase = self.phase != Some(report.phase);
        let due = self.pushed_at.is_none_or(|at| now.duration_since(at) >= PULSE_INTERVAL);
        let kept = new_phase
            || due
            || match percent {
                Some(percent) => self.percent != Some(percent) || report.current == report.total,
                None if pulse => !self.pulsed,
                None => report.current == 1 || report.current % 1000 == 0,
            };
        if !kept {
            return false;
        }
        if new_phase || percent.is_some() {
            self.percent = percent;
        }
        self.phase = Some(report.phase);
        self.pushed_at = Some(now);
        // A phase's first report can look like a pulse (`Scanning` starts at 0 of 0); it is kept as the phase change
        // and is not the build's first pulse.
        self.pulsed |= pulse && !new_phase;
        true
    }
}

/// Sends `progress` of job `job` as a `progress` push to each request attached to the job (`progress_requests`), in
/// the order they attached; a job with no request attached sends nothing. The requests are read under the service
/// lock and sent with it released, so a slow send holds up no other work.
pub(crate) fn push_build_progress(shared: &ServiceShared, job: &str, progress: &IndexProgress) {
    let requests = shared.lock().progress_requests.get(job).cloned().unwrap_or_default();
    for request in requests {
        (shared.options.send)(&BuilderToServer::Push(BuilderPush::Progress { request, progress: progress.clone() }));
    }
}

/// What a build's result makes of the job: a success is done; a result that is not a success (a resolution a store
/// error stopped, a build that did not run to the end) or a store error is a failed build, with why.
pub(crate) fn build_outcome(built: Result<IndexResult, StoreError>) -> Result<(), WatchSyncError> {
    let failed = |why: String| WatchSyncError::Failed(format!("the cold build failed: {why}"));
    match built {
        Ok(result) if result.success => Ok(()),
        Ok(result) => Err(failed(match result.resolution {
            ResolutionOutcome::Failed { error } => format!("resolution stopped: {error}"),
            _ => "it did not run to the end".to_string(),
        })),
        Err(e) => Err(failed(classify_store_error(&e.into()).message().to_string())),
    }
}
