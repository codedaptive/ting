//! Fit completeness detail without costing the pointer entries a trimmed note must yield to.
use crate::{room_for_lines, EpilogueOptions, FittedEpilogue};
use search::search::js_length;
const HEADER: &str = "**Not shown above — explore these names for their source**";
fn fit_pointers(space: i64, entries: &[String], omitted: usize) -> (Vec<String>, usize) {
    if entries.is_empty() {
        return (Vec::new(), 0);
    }
    let head = vec![HEADER.into(), String::new()];
    let mut left = space - room_for_lines(&head);
    if left < 0 {
        return (Vec::new(), 0);
    }
    let mut taken = 0;
    for entry in entries {
        let dropped = entries.len() - taken - 1 + omitted;
        let tail = if dropped > 0 { room_for_lines(&[format!("- ... and {dropped} more files")]) } else { 0 };
        let cost = js_length(entry) as i64 + 1;
        if cost + tail > left {
            break;
        }
        left -= cost;
        taken += 1;
    }
    if taken == 0 {
        return (Vec::new(), 0);
    }
    let mut block = head;
    block.extend(entries[..taken].iter().cloned());
    let dropped = entries.len() - taken + omitted;
    if dropped > 0 {
        block.push(format!("- ... and {dropped} more files"));
    }
    (block, taken)
}
pub fn fit_explore_epilogue(opts: &EpilogueOptions) -> FittedEpilogue {
    let mut room = opts.room;
    let pointer_need = opts.pointer_entries.first().map_or(0, |entry| {
        room_for_lines(&[
            HEADER.into(),
            String::new(),
            entry.clone(),
            format!("- ... and {} more files", opts.pointer_entries.len() - 1 + opts.pointer_omitted),
        ])
    });
    let pointer_min = if opts.note_yields && pointer_need <= room { pointer_need } else { 0 };
    let entries_beside =
        |b: &[String]| fit_pointers(room - room_for_lines(b), &opts.pointer_entries, opts.pointer_omitted).1;
    let floor = if opts.note_yields { opts.note_candidates.last().map_or(0, |b| entries_beside(b)) } else { 0 };
    let note = opts
        .note_candidates
        .iter()
        .find(|b| room_for_lines(b) + pointer_min <= room && (!opts.note_yields || entries_beside(b) >= floor))
        .cloned()
        .unwrap_or_default();
    room -= room_for_lines(&note);
    let pointers = fit_pointers(room, &opts.pointer_entries, opts.pointer_omitted).0;
    room -= room_for_lines(&pointers);
    FittedEpilogue { note, pointers, room }
}
