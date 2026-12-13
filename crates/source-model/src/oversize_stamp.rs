//! `oversize_stamp`: what stands in for the content of a file over the size limit.

/// `ccting:oversize:<size>`: the fork's `oversizeStamp` in purpose, with Ting's own prefix. Such a file is never
/// parsed, so its bytes are never read just to hash them. The stamp depends on the size alone: change detection
/// compares it with the stored hash, so a same-size rewrite of an oversize file is not a change (nothing about it is
/// indexed), while crossing the limit either way is.
pub fn oversize_stamp(size: u64) -> String {
    format!("ccting:oversize:{size}")
}
