use std::path::Path;

use super::ParallelResolve;
use ::store::Store;

#[derive(Clone, Copy)]
pub(super) struct DriveParallelJob<'a> {
    pub(super) store: &'a Store,
    pub(super) root: &'a Path,
    pub(super) files: Option<&'a [String]>,
    pub(super) options: ParallelResolve,
    pub(super) batch_size: usize,
    pub(super) fan_out_from: usize,
}
