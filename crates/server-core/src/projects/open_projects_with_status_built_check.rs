use super::{OpenProjects, StatusBuiltCheck};

impl OpenProjects {
    pub fn with_status_built_check(self, check: StatusBuiltCheck) -> OpenProjects {
        OpenProjects {
            status_built_check: Some(check),
            ..self
        }
    }
}
