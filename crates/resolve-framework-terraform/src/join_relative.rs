//! `join_relative`: a module's local source as a stored directory (fork 4fdda779
//! src/resolution/frameworks/terraform.ts:250-258, `normalizeRel(joinDirs(base, rel))`).

use ::shared_text::posix_normalize;

/// `base` joined with a `./` or `../` source, `..` taken back lexically (`path.normalize`), in the stored shape: no
/// trailing `/`, `""` for the project root.
pub(crate) fn join_relative(base: &str, rel: &str) -> String {
    // terraform.ts:252: the root joins as '' so the result carries no leading `./`.
    let joined = if base.is_empty() { rel.to_owned() } else { format!("{base}/{rel}") };
    let normalized = posix_normalize(&joined);
    // terraform.ts:257: trailing slashes go. The fork spells the root '.', the port `""` (`ResolutionContext`), so
    // `posix_normalize`'s `.` for an empty path becomes `""`.
    match normalized.trim_end_matches('/') {
        "." => String::new(),
        trimmed => trimmed.to_owned(),
    }
}
