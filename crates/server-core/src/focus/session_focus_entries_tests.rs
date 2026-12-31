// codechi:test zit
use super::{session_focus_entries, MAX_FOCUS_ENTRIES};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn keeps_normalised_entries_in_order_without_duplicates() {
    assert_eq!(
        session_focus_entries(&strings(&["src/", "lib", "src", "./lib/"])),
        strings(&["src", "lib"])
    );
}

#[test]
fn no_entries_or_any_whole_repository_entry_is_no_focus() {
    assert!(session_focus_entries(&[]).is_empty());
    assert!(session_focus_entries(&strings(&["src", "."])).is_empty());
    assert!(session_focus_entries(&strings(&["src", ""])).is_empty());
}

#[test]
fn invalid_entries_are_dropped_and_the_valid_ones_still_apply() {
    assert_eq!(
        session_focus_entries(&strings(&["/abs", "src", "../out"])),
        strings(&["src"])
    );
    assert!(session_focus_entries(&strings(&["/abs", ".."])).is_empty());
}

#[test]
fn only_the_first_entries_up_to_the_cap_are_read() {
    let many: Vec<String> = (0..MAX_FOCUS_ENTRIES + 5)
        .map(|i| format!("d{i}"))
        .collect();
    assert_eq!(session_focus_entries(&many).len(), MAX_FOCUS_ENTRIES);
}
