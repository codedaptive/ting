use super::{ProjectHandle, StatusProject};
use std::path::Path;

impl ProjectHandle for StatusProject {
    fn root(&self) -> &Path {
        &self.root
    }
}
