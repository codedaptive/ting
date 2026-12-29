use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use ::shared::{FileRead, FileRequest, FileSource, FileSourceError};

struct HeldWindow {
    id: usize,
    limit: u64,
    results: Vec<Result<FileRead, FileSourceError>>,
}

pub(crate) struct LeftOutBatch<'a> {
    pub(super) inner: &'a dyn FileSource,
    windows: Vec<Vec<FileRequest>>,
    pub(super) positions: HashMap<PathBuf, (usize, usize)>,
    held: Mutex<Option<HeldWindow>>,
}

impl<'a> LeftOutBatch<'a> {
    pub(crate) fn new(inner: &'a dyn FileSource, left_out: Vec<PathBuf>, chunk: usize) -> Self {
        let mut current = HashMap::new();
        let mut windows: Vec<Vec<FileRequest>> = Vec::new();
        let mut positions = HashMap::with_capacity(left_out.len());
        for path in left_out {
            let id = current
                .entry(path.extension().map(ToOwned::to_owned))
                .or_insert(windows.len());
            if *id == windows.len() || windows[*id].len() == chunk {
                *id = windows.len();
                windows.push(Vec::new());
            }
            let window = &mut windows[*id];
            positions.insert(path.clone(), (*id, window.len()));
            window.push(FileRequest { path, size: None });
        }
        Self { inner, windows, positions, held: Mutex::new(None) }
    }

    pub(super) fn read_window(
        &self,
        id: usize,
        index: usize,
        request: &FileRequest,
        limit: u64,
    ) -> Result<FileRead, FileSourceError> {
        let mut held = self.held.lock().unwrap_or_else(|error| error.into_inner());
        if held.as_ref().is_some_and(|window| window.id != id) {
            *held = None;
        }
        let window = held.get_or_insert_with(|| HeldWindow {
            id,
            limit,
            results: self.inner.read_files(&self.windows[id], limit),
        });
        if window.limit == limit {
            window.results.get(index).cloned()
        } else {
            self.inner.read_files(std::slice::from_ref(request), limit).pop()
        }
        .ok_or_else(|| FileSourceError::Io("read_files returned too few results".into()))?
    }
}
