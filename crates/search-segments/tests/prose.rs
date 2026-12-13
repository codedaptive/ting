//! `extract_prose_candidates`: the fork's `__tests__/identifier-segments.test.ts` (extractProseCandidates).

use search_segments::extract_prose_candidates;

#[test]
fn caps_candidates_and_skips_unsegmented_script_runs() {
    let many = (0..25u8)
        .map(|i| format!("distinctword{}", (b'a' + i) as char))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(extract_prose_candidates(&many).len(), 16);
    assert!(
        extract_prose_candidates("請解釋一下這個訂單狀態機的整體運作流程與架構設計方式").is_empty()
    );
    assert_eq!(
        extract_prose_candidates("修复这个拼写错误"),
        vec!["修复这个拼写错误"]
    );
}

#[test]
fn drops_digit_only_sub_4_char_and_stop_words() {
    assert!(extract_prose_candidates("fix the bug in v2 at 1234").is_empty());
    assert!(extract_prose_candidates("please rename this function").is_empty());
    assert!(extract_prose_candidates("").is_empty());
}

#[test]
fn dedupes_in_order_of_appearance() {
    assert_eq!(
        extract_prose_candidates("state State machine STATE"),
        vec!["state", "machine"]
    );
}
