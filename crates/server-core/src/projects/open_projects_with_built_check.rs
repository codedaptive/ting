use super::{BuiltCheck, OpenProjects};

impl OpenProjects {
    pub fn with_built_check(self, check: BuiltCheck) -> OpenProjects {
        OpenProjects {
            built_check: Some(check),
            ..self
        }
    }
}
