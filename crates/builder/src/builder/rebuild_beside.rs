use std::io;
use std::path::Path;

use super::build_beside::build_beside;
use super::build_failure::BuildFailure;
use ::index::{discard_project_index, IndexResult};

pub(super) fn rebuild_beside<F>(db: &Path, build: F) -> Result<IndexResult, BuildFailure>
where
    F: FnOnce(&Path) -> Result<IndexResult, BuildFailure>,
{
    build_beside(db, build, |error| failure(db, &error)).map_err(|mut failed| {
        match discard_project_index(db) {
            Ok(None) => {}
            Ok(Some(warning)) => failed.warnings.push(warning),
            Err(error) => failed.warnings.push(format!("could not discard {}: {error}", db.display())),
        }
        failed
    })
}

fn failure(db: &Path, error: &io::Error) -> BuildFailure {
    BuildFailure {
        message: format!("could not rebuild the index at {} beside it: {error}", db.display()),
        warnings: Vec::new(),
    }
}
