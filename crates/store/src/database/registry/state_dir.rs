use std::path::Path;

use super::Registry;

impl Registry {
    pub(in crate::database) fn state_dir(&self) -> &Path {
        &self.state_dir
    }
}
