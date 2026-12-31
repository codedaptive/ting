// codechi:test rit
//! The final hard-ceiling drop through a real session. The first answer shows the held method and records its lines. The
//! second query names it again with a fresh function and is padded to 9900 units: its section's back-reference repeats
//! the 5000-character name and is added after the render stage has checked the budget, so the finish stage must drop
//! the section whole and say so. The third call shows the fresh function, and its record covers the marker line.
use std::ffi::OsStr;

use serde_json::json;
use ::tool_explore::explore::dedup::with_explore_dedup;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_ceiling_fixture::{
    cap_source, capped_query, held_name, held_query, FRESH_LINE, FRESH_MARKER, PATH,
};
use super::tool_explore_session_fixture::{ask, engine, session, snapshot};
use super::tool_explore_session_read::{
    assert_delivered_exactly, call_count, covers_line, project_of, recorded_file, section_source, utf16,
};

// One indexed file selects a 13,000-unit output budget; the final ceiling is 3/2 of that (below the 25,000 cap).
const CEILING: u64 = 19_500;
const EXPLORE: &str = "explore";

/// The first and last 200 characters of an answer, for a failure message that does not print the whole answer.
fn excerpt(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let head: String = chars.iter().take(200).collect();
    let tail: String = chars.iter().skip(chars.len().saturating_sub(200)).collect();
    format!("[{} chars] {head} ... {tail}", chars.len())
}

#[test]
fn rit_the_final_cap_drops_an_overflowing_section_whole_and_the_next_calls_deliver() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let held = held_name();
        let source = cap_source(&held);
        let repo = IndexedRepo::new("explore-session-ceiling", &[(PATH, source.as_str())]);
        let root = repo.root();
        let s = session(&engine(), root);
        let capped = capped_query(&held);
        // Preconditions: the capped query is 9900 UTF-16 units, under the 10000 input cap, and the file is past 280 lines.
        assert_eq!(utf16(&capped), 9900);
        assert!(source.lines().count() > 280, "the file has {} lines", source.lines().count());

        // First call: the held method only. It must deliver at least eight of its lines and nothing of the fresh function.
        let first = ask(&s, EXPLORE, json!({"projectPath": root, "query": held_query(&held), "maxFiles": 1}));
        assert!(!first.is_error, "{}", excerpt(&first.text));
        let status = snapshot(&s, root);
        let held_file = recorded_file(&status, root, 0, PATH)
            .unwrap_or_else(|| panic!("call 1 records no span of {PATH}: {status}"));
        let held_ranges = &held_file["ranges"];
        let held_lines = (2..=12).filter(|&line| covers_line(held_ranges, line)).count();
        assert!(held_lines >= 8, "call 1 records {held_lines} held lines, need 8: {held_file}");
        assert!(!covers_line(held_ranges, FRESH_LINE), "call 1 records the fresh line: {held_file}");
        assert!(!first.text.contains("fresh-delta-body"), "{}", excerpt(&first.text));
        assert_delivered_exactly(&first.text, PATH, held_ranges, &source);

        // Second call: the held method and the fresh function, with the padded query. The finish stage must drop the
        // section whole and say so; the answer stays within the ceiling and carries no source of the file.
        let second = ask(&s, EXPLORE, json!({"projectPath": root, "query": capped, "maxFiles": 1}));
        assert!(!second.is_error, "{}", excerpt(&second.text));
        let second_units = utf16(&second.text);
        assert!(
            second.text.contains("output truncated to budget"),
            "the finish stage did not drop a section: {}",
            excerpt(&second.text)
        );
        assert!(second_units <= CEILING, "the answer is {second_units} UTF-16 units, over {CEILING}");
        assert!(
            !second.text.lines().any(|line| line.starts_with("**`src/cap.ts`**")),
            "a dropped section's header survived: {}",
            excerpt(&second.text)
        );
        assert!(!second.text.contains("```"), "a source fence survived: {}", excerpt(&second.text));
        assert!(
            !second.text.contains("fresh-delta-body") && !second.text.contains("Already sent earlier"),
            "the dropped section's source or pointer survived: {}",
            excerpt(&second.text)
        );
        let status = snapshot(&s, root);
        assert_eq!(call_count(&status, root), 2, "{status}");
        let project = project_of(&status, root).unwrap();
        let emitted = &project["calls"][1];
        assert_eq!(emitted["index"], 2, "{emitted}");
        assert!(emitted["files"].as_array().unwrap().is_empty(), "{emitted}");
        assert_eq!(emitted["sourceBytes"], json!(0), "{emitted}");
        assert_eq!(emitted["responseBytes"], json!(second_units), "{emitted}");

        // Third call: the fresh function alone. Its exact numbered marker must be shown, and its record must cover it.
        let third = ask(&s, EXPLORE, json!({"projectPath": root, "query": "freshDelta", "maxFiles": 1}));
        assert!(!third.is_error, "{}", excerpt(&third.text));
        let shown = section_source(&third.text, PATH)
            .unwrap_or_else(|| panic!("call 3 shows no source of {PATH}: {}", excerpt(&third.text)));
        let marker = format!("{FRESH_LINE}\t{FRESH_MARKER}");
        assert!(shown.contains(&marker.as_str()), "call 3 lacks {marker:?}: {}", excerpt(&third.text));
        let status = snapshot(&s, root);
        assert_eq!(call_count(&status, root), 3, "{status}");
        let fresh_file = recorded_file(&status, root, 2, PATH)
            .unwrap_or_else(|| panic!("call 3 records no span of {PATH}: {status}"));
        assert!(covers_line(&fresh_file["ranges"], FRESH_LINE), "{fresh_file}");
        assert_delivered_exactly(&third.text, PATH, &fresh_file["ranges"], &source);
    });
}
