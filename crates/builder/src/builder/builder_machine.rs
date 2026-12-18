pub trait BuilderMachine: Send + Sync {
    fn cores(&self) -> usize;

    fn available_memory(&self) -> u64;

    fn resident_memory(&self) -> u64;
}
