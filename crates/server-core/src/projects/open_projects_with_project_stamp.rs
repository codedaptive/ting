use super::{OpenProjects, ProjectStamp};

impl OpenProjects {
    pub fn with_project_stamp(mut self, stamp: ProjectStamp) -> OpenProjects {
        self.stamp = Some(stamp);
        self
    }
}
