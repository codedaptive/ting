#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PoolStart {
    #[default]
    NotTried,
    Started { workers: usize },
    Failed { reason: String },
}
