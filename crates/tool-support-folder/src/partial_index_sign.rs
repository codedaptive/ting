//! `PARTIAL_INDEX_SIGN`: the sign a partial folder's answers carry.

/// The one wording of the sign on every successful `ProjectTool` answer from a partial folder (added in `answer_call`;
/// the CLI's own renderings write this same constant themselves, a JSON answer's on stderr) (an answer
/// from an index that does not cover the whole repository says so). Such an index holds only the folder's paths, so
/// callers, dependents, tests and files outside it are silently absent from the answer unless the answer names the gap.
pub const PARTIAL_INDEX_SIGN: &str = "> **Partial index:** this folder holds only part of the repository, and its index covers only the folder's paths. Anything outside the folder (callers, dependents, tests, files) is missing from this answer.";
