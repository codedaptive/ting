/// Port of grep-core.ts `RawHit`: current line text and its first match's untrimmed UTF-16 column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawHit {
    pub path: String,
    pub line: u32,
    pub text: String,
    /// Lone high surrogate retained by the fork's 160-unit text cut.
    pub cut_surrogate: Option<u16>,
    pub column: Option<u32>,
}
