//! The source line of a byte offset, shared by Express and Spring (fork 4fdda779
//! src/resolution/frameworks/express.ts:104,213,250 and java.ts:254,303,463,494:
//! `safe.slice(0, at).split('\n').length`).

/// 1-based line of byte offset `at` in `text`.
pub fn line_at(text: &str, at: usize) -> u32 {
    let newlines = text.as_bytes()[..at.min(text.len())].iter().filter(|b| **b == b'\n').count();
    u32::try_from(newlines).unwrap_or(u32::MAX).saturating_add(1)
}
