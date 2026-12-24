#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptReason {
    Foreign,
    EditedGitignore,
    Link,
    Lock,
    KeyHeld,
}
