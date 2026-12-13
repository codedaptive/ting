//! `mention_pattern_bytes`: the byte budget of one text-mention pattern on this platform (fork orphans.ts
//! `mentionPatternBytes`). Its answer outside Windows, `MENTION_PATTERN_BYTES`, is in mention_pattern_bytes_const.rs.



/// Bytes one text-mention pattern may take on Windows. The budget sizes each batch of names, and with the hit cap
/// (`MENTION_SEARCH_CAP`) a batch's size decides which names share a capped search, and so which mentions and mention
/// counts orphans reports; the value is the fork's, so those answers match the fork's.
const MENTION_PATTERN_BYTES_WINDOWS: usize = 16 * 1024;

/// The byte budget for one mention pattern on this platform: 16 KiB on Windows, `MENTION_PATTERN_BYTES` elsewhere.
pub fn mention_pattern_bytes() -> usize {
    if cfg!(windows) {
        MENTION_PATTERN_BYTES_WINDOWS
    } else {
        MENTION_PATTERN_BYTES
    }
}

/// Bytes one text-mention pattern may take outside Windows. The budget sizes each batch of names, and with the hit cap
/// (`MENTION_SEARCH_CAP`) a batch's size decides which names share a capped search, and so which mentions and mention
/// counts orphans reports; the value is the fork's, so those answers match the fork's.
pub const MENTION_PATTERN_BYTES: usize = 64 * 1024;

/// The most hits one batched text-mention search keeps. The names a capped run leaves unsettled are searched again,
/// so coverage does not depend on the cap's size; a name searched alone keeps this many plus as many as the largest
/// own span of its unmentioned suspects can hold.
pub const MENTION_SEARCH_CAP: usize = 10_000;
