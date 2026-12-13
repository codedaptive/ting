//! `MacroWalkVisit`: the walk's record of a file's last visit.

/// The truth the visit was entered with, the walk's version when it started and ended, and the files on the recursion
/// stack it cut (fork `visits`, cpp-macro-visibility.ts:306): a visit that changed nothing (`start == end`) repeats
/// when entered again the same way at the same version.
pub(crate) struct MacroWalkVisit {
    pub(crate) inherited: Option<bool>,
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) cuts: Vec<String>,
}
