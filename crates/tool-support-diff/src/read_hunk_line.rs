//! `read_hunk_line`: one line of an open hunk's body, for `apply_hunks` (fork diff.ts:356-397).

use crate::hunk_cursor::HunkCursor;
use crate::{Hunk, HunkLine};
use search::search::is_js_whitespace;

/// Text kept per hunk, and per file, in `Hunk.lines`. A regenerated lockfile can be one hunk of 40,000 lines: its
/// ranges still seed the graph, while the caps bound how much of its text is held in memory. The caps do not decide
/// what seeding sets aside: that reads the hunk's `HunkShape`, counted over every line (fork diff.ts:123-129).
const MAX_HUNK_LINES: usize = 24;
const MAX_FILE_LINES: u32 = 200;

/// One line inside the open hunk, counted against the header's counts; `hunk` is `None` while reading a skipped
/// file's hunk. A line is blank when every character is JavaScript whitespace (`is_js_whitespace`), as the fork's
/// `trim() === ''` reads it. Blank added lines and removed lines are counted into the shape whether or not the caps
/// keep their text. A context line (`--unified=0` asks for none) occupies a line of both images;
/// `\ No newline at end of file` occupies none.
pub(crate) fn read_hunk_line(cur: &mut HunkCursor, hunk: Option<&mut Hunk>, line: &str) {
    let text = line.get(1..).unwrap_or("");
    let blank = text.chars().all(is_js_whitespace);
    match line.as_bytes().first() {
        Some(b'+') if cur.new_left > 0 => {
            cur.new_left -= 1;
            if let Some(hunk) = hunk {
                if let Some(shape) = hunk.shape.as_mut().filter(|_| blank) {
                    shape.blank_added.push(cur.next);
                }
                push_line(hunk, HunkLine { n: Some(cur.next), sign: '+', text: text.to_owned() }, &mut cur.kept);
            }
            cur.next = cur.next.saturating_add(1);
        }
        Some(b'-') if cur.old_left > 0 => {
            cur.old_left -= 1;
            if let Some(hunk) = hunk {
                cur.removed_non_blank |= !blank;
                if let Some(shape) = hunk.shape.as_mut() {
                    shape.removed += 1;
                    shape.removed_all_blank = !cur.removed_non_blank;
                }
                push_line(hunk, HunkLine { n: None, sign: '-', text: text.to_owned() }, &mut cur.kept);
            }
        }
        Some(b' ') if cur.old_left > 0 && cur.new_left > 0 => {
            cur.old_left -= 1;
            cur.new_left -= 1;
            cur.next = cur.next.saturating_add(1);
        }
        _ => {}
    }
}

/// Keeps `line` in `hunk` unless either cap is reached, else counts it as dropped; `kept` counts it either way.
fn push_line(hunk: &mut Hunk, line: HunkLine, kept: &mut u32) {
    let within_file = *kept < MAX_FILE_LINES;
    *kept = kept.saturating_add(1);
    if within_file && hunk.lines.len() < MAX_HUNK_LINES {
        hunk.lines.push(line);
    } else {
        hunk.dropped += 1;
    }
}
