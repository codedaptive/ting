use super::*;

pub(super) fn rit_toggled_per_call_keeps_history_and_proves_only_what_was_delivered() {
    let repo = two_files("activation-toggle");
    let root = repo.root();
    let s = session(&engine(), root);
    // Off: both files in full, recorded as call 1.
    assert_both_in_full(&explore_with(&s, root, None));
    // On: call 1 holds both, so this call points at one and sends the other.
    assert_held_pointer(&s, root, &explore_with(&s, root, Some("1")));
    // Alpha changes on disk between calls, unindexed. Off again sends beta in full and leaves alpha's source out as
    // stale, and records only beta, the file it showed.
    std::fs::write(root.join("src/alpha.ts"), ALPHA.replace("alpha-body", ALPHA_EDITED)).unwrap();
    let before_off = snapshot(&s, root);
    let third = explore_with(&s, root, None);
    assert_alpha_left_out_as_stale(&third);
    assert!(pointed_at(&third.text).is_empty(), "{}", third.text);
    assert!(third.text.contains("beta-body"), "{}", third.text);
    let after_off = snapshot(&s, root);
    assert_eq!(call_count(&after_off, root), 3, "{after_off}");
    assert_eq!(&calls_of(&after_off, root)[..2], &calls_of(&before_off, root)[..], "the off call changed history");
    assert_eq!(recorded_paths(&after_off, root, 2), ["src/beta.ts"]);
    let disk = std::fs::read_to_string(root.join("src/beta.ts")).unwrap();
    let record = recorded_file(&after_off, root, 2, "src/beta.ts").expect("call 3 records beta");
    assert_eq!(record["fingerprint"], json!(file_fingerprint(&disk)));
    assert_delivered_exactly(&third.text, "src/beta.ts", &record["ranges"], &disk);
    // On again: alpha is still stale, so it is neither shown nor pointed at from call 1's record. Beta is held, but
    // with no other source new, a wholly back-referenced answer sends its held file in full, so beta is shown and is
    // the one file call 4 records.
    let fourth = explore_with(&s, root, Some("1"));
    assert_alpha_left_out_as_stale(&fourth);
    assert!(pointed_at(&fourth.text).is_empty(), "{}", fourth.text);
    assert!(fourth.text.contains("beta-body"), "{}", fourth.text);
    let status = snapshot(&s, root);
    assert_eq!(recorded_paths(&status, root, 3), ["src/beta.ts"]);
    let record = recorded_file(&status, root, 3, "src/beta.ts").expect("call 4 records beta");
    assert_delivered_exactly(&fourth.text, "src/beta.ts", &record["ranges"], &disk);
    assert_eq!(call_count(&status, root), 4, "{status}");
}
