use super::fenced::fenced;
use super::open_projects_open_in::SHUTTING_DOWN;
use super::{OpenProjects, ProjectHandle, ProjectTable};
use std::path::PathBuf;
use std::sync::{Arc, MutexGuard};

pub(super) enum TakeOrOpen<'a> {
    Fenced,
    Got {
        table: MutexGuard<'a, ProjectTable>,
        handle: Arc<dyn ProjectHandle>,
    },
}

impl OpenProjects {
    pub(super) fn take_or_open<'a>(
        &'a self,
        mut table: MutexGuard<'a, ProjectTable>,
        id: &(PathBuf, Option<String>),
        stamp: &Option<String>,
        stack: &[PathBuf],
    ) -> Result<TakeOrOpen<'a>, String> {
        let mut opened = None;
        let mut replaced = None;
        loop {
            if table.closed {
                return Err(SHUTTING_DOWN.to_string());
            }
            if fenced(&table, id, stack) {
                return Ok(TakeOrOpen::Fenced);
            }
            if let Some(i) = table.rows.iter().position(|r| r.root == id.0 && r.folder == id.1) {
                let row = table.rows.remove(i);
                if row.stamp == *stamp {
                    return Ok(TakeOrOpen::Got {
                        table,
                        handle: row.handle,
                    });
                }
                replaced = Some(row);
            }
            if let Some(handle) = opened {
                return Ok(TakeOrOpen::Got {
                    table,
                    handle,
                });
            }
            if table.opening.contains(id) {
                table = self.changed.wait(table).unwrap_or_else(|e| e.into_inner());
                continue;
            }
            table.opening.insert(id.clone());
            drop(table);
            drop(replaced.take());
            let result = self.open_new(&id.0, id.1.as_deref());
            table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.opening.remove(id);
            self.changed.notify_all();
            opened = Some(result?);
        }
    }
}
