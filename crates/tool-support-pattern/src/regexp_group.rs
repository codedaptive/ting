/// A disjunction frame for V8 `ParserState`, used by grep-core.ts's pattern check.
#[derive(Default)]
pub(super) struct RegexpGroup {
    pub(super) name: Option<String>,
    pub(super) capture_index: usize,
    pub(super) lookbehind: bool,
    // A capture in an earlier alternative cannot participate in this one.
    pub(super) excluded: Vec<(usize, usize)>,
}
