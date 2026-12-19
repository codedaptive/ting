use super::{OpenProjects, StatusOpener};

impl OpenProjects {
    pub fn with_status_opener(mut self, opener: StatusOpener) -> OpenProjects {
        self.status_opener = Some(opener);
        self
    }
}
