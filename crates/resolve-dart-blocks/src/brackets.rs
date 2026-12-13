//! `Brackets`: the bracket pairs of the blanked Dart code, and where an offset sits among them.

/// Every bracket of the code (fork `Brackets`, `dart-local-scope.ts:466-473`), by index in order of offset: where it
/// is (`at`), the index of its partner (`partner`, `None` unpaired) and of the open bracket around it (`parent`).
#[derive(Debug, Default)]
pub struct Brackets {
    pub at: Vec<usize>,
    pub partner: Vec<Option<usize>>,
    pub parent: Vec<Option<usize>>,
}
