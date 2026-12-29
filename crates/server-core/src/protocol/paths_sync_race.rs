use super::FreshSyncError;
use std::sync::mpsc::Receiver;

pub enum PathsSyncRace {
    Done(Result<::builder::PathsSync, FreshSyncError>),
    StillRunning(Receiver<Result<::builder::PathsSync, FreshSyncError>>),
}
