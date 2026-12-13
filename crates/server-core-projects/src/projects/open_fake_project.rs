//! The opener of the stand-in project.

use super::{FakeProject, ProjectOpener};
use tool_protocol::ProjectHandle;
use std::path::Path;
use std::sync::Arc;

/// An opener that opens any root as a `FakeProject`: the opener of tests and of `Session::new`. `serve` opens
/// with the tools lane's `open_indexed_project`.
pub fn open_fake_project() -> ProjectOpener {
    Arc::new(|root: &Path| {
        Ok(Arc::new(FakeProject {
            root: root.to_path_buf(),
        }) as Arc<dyn ProjectHandle>)
    })
}
