// codechi:test zut
//! `extract_prose_candidates`: the fork's `__tests__/identifier-segments.test.ts` (extractProseCandidates).

use crate::search::segments::extract_prose_candidates;

#[test]
fn keeps_content_words_and_drops_short_function_words() {
    assert_eq!(
        extract_prose_candidates("comment marche la state machine des commandes ?"),
        vec!["comment", "marche", "state", "machine", "commandes"]
    );
}

#[test]
fn strips_diacritics() {
    assert_eq!(
        extract_prose_candidates("la résolution des références"),
        vec!["resolution", "references"]
    );
}

#[test]
fn splits_on_apostrophes() {
    assert_eq!(
        extract_prose_candidates("explique l'architecture du module de stock"),
        vec!["explique", "architecture", "module", "stock"]
    );
}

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
