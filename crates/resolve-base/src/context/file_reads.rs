pub trait FileReads: Sync {
    fn read_file(&self, path: &str) -> Option<String>;
}
