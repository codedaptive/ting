//! `Scope`: where a Dart name is bound.

/// Where a name is bound: byte offsets into the file's source, both inclusive (fork `Scope`,
/// `dart-local-scope.ts:29-35`). `function` marks a local function's name, which a call can reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub start: usize,
    pub end: usize,
    pub function: bool,
}
