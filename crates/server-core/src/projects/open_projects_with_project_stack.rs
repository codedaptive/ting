use super::{OpenProjects, ProjectStack};

impl OpenProjects {
    pub fn with_project_stack(mut self, stack: ProjectStack) -> OpenProjects {
        self.stack = Some(stack);
        self
    }
}
