use super::JobTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRecord {
    pub job_id: i64,
    pub target: JobTarget,
    pub needs: Vec<String>,
}
