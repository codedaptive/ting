//! `changed_file_json`: a changed file as the json report prints it.

use serde_json::{json, Map, Value};
use tool_support::queries_shared::{ChangedFile, Hunk, LineRange};

/// `f` in the fork's object order (diff.ts:61-67): `path`, `status`, `oldPath` only for a rename, `ranges`,
/// `hunks`. Whether its ranges were unread is not printed: the fork keeps that beside the file, not on it.
pub(crate) fn changed_file_json(f: &ChangedFile) -> Value {
    let mut map = Map::new();
    map.insert("path".into(), f.path.clone().into());
    map.insert("status".into(), f.status.as_str().into());
    if let Some(old) = &f.old_path {
        map.insert("oldPath".into(), old.clone().into());
    }
    map.insert(
        "ranges".into(),
        f.ranges
            .iter()
            .map(|r| Value::from(range_json(r)))
            .collect(),
    );
    map.insert("hunks".into(), f.hunks.iter().map(hunk_json).collect());
    map.into()
}

/// A range's keys (diff.ts:345-346): `start`, `end`, then `deletion: true` only for a pure deletion.
fn range_json(r: &LineRange) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("start".into(), r.start.into());
    map.insert("end".into(), r.end.into());
    if r.deletion {
        map.insert("deletion".into(), true.into());
    }
    map
}

/// A hunk as render.ts:63 prints it: its range's keys, `lines` with only each line's number and sign (not its
/// text), and `dropped`. The counted shape is not printed: the fork keeps it beside the hunk, not on it.
fn hunk_json(h: &Hunk) -> Value {
    let mut map = range_json(&h.range);
    let lines: Vec<Value> = h
        .lines
        .iter()
        .map(|l| json!({ "n": l.n, "sign": l.sign.to_string() }))
        .collect();
    map.insert("lines".into(), lines.into());
    map.insert("dropped".into(), h.dropped.into());
    map.into()
}
