//! `apply_hunks`: a `--unified=0` patch's hunks attached to the files of the name-status pass (fork
//! diff.ts:277-355). The lines of an open hunk's body are read by `read_hunk_line`, which holds the text caps.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::hunk_cursor::HunkCursor;
use crate::read_hunk_line::read_hunk_line;
use crate::strip_prefix::strip_prefix;
use crate::{ChangedFile, Hunk, HunkShape, LineRange};

/// `@@ -oldStart[,oldCount] +newStart[,newCount] @@`; a missing count is 1 (fork diff.ts:121).
static HUNK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^@@ -[0-9]+(?:,([0-9]+))? \+([0-9]+)(?:,([0-9]+))? @@")
        .unwrap_or_else(|err| panic!("invalid hunk header regex: {err}"))
});

/// Attaches each hunk's post-image range, the text the caps keep and its `HunkShape` (always `Some`) to its file,
/// in place. Hunks of a path not in `files`, or of a `+++ /dev/null` (deleted) file, are skipped.
///
/// A hunk's body is read by the counts in its `@@` header: until its pre-image lines (`-` and context) and
/// post-image lines (`+` and context) are all delivered, every line is content. Only a line outside a hunk can be a
/// `+++` or `@@` header, so an added line whose text is `++ b/y.ts` stays a line of its hunk. A `diff --git ` line
/// closes any hunk, met or not: no content line can begin with it.
pub fn apply_hunks(files: &mut [ChangedFile], patch: &str) {
    let by_path: HashMap<String, usize> = files.iter().enumerate().map(|(i, f)| (f.path.clone(), i)).collect();
    let mut cur = HunkCursor::default();
    for line in patch.split('\n') {
        if line.starts_with("diff --git ") {
            cur = HunkCursor::default();
            continue;
        }
        if cur.old_left > 0 || cur.new_left > 0 {
            let hunk = cur.file.filter(|_| cur.recording).and_then(|i| files[i].hunks.last_mut());
            read_hunk_line(&mut cur, hunk, line);
            continue;
        }
        if let Some(raw) = line.strip_prefix("+++ ") {
            cur.file = if raw == "/dev/null" { None } else { by_path.get(&strip_prefix(raw)).copied() };
            cur.recording = false;
            cur.kept = 0;
        } else if line.starts_with("@@") {
            open_hunk(files, &mut cur, line);
        }
        // Anything else outside a hunk (`index`, `--- a/x`, rename and mode lines, `\ No newline at end of file`
        // after a hunk's last line) carries nothing.
    }
}

/// Takes a hunk header's counts, even for a skipped file (its body must be consumed as content too), and records
/// the hunk when its file is one of `files`. `+N,0` is a deletion gap after line N (0 at the top): git reports the
/// line before the gap, and the range is flagged so seeding asks for a symbol spanning both sides.
fn open_hunk(files: &mut [ChangedFile], cur: &mut HunkCursor, line: &str) {
    cur.recording = false;
    let Some(caps) = HUNK_RE.captures(line) else {
        return;
    };
    let number = |i: usize| caps.get(i).map_or(Some(1), |m| m.as_str().parse::<u32>().ok());
    let (Some(old), Some(start), Some(count)) = (number(1), number(2), number(3)) else {
        return;
    };
    cur.old_left = old;
    cur.new_left = count;
    cur.next = start;
    let Some(file) = cur.file.map(|i| &mut files[i]) else {
        return;
    };
    let range = LineRange { start, end: start.saturating_add(count.saturating_sub(1)), deletion: count == 0 };
    file.ranges.push(range);
    file.hunks.push(Hunk { range, lines: Vec::new(), dropped: 0, shape: Some(HunkShape::default()) });
    cur.recording = true;
    cur.removed_non_blank = false;
}
