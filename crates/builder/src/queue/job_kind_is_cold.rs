use super::JobKind;

impl JobKind {
    pub fn is_cold(self) -> bool {
        matches!(self, JobKind::ColdBuild | JobKind::BuildRootGraph)
    }
}
