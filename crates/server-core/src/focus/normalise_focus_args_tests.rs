// codechi:test zit
use super::{normalise_focus_args, FocusArgError, MAX_FOCUS_ENTRIES};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn normalises_each_value_in_order_keeping_duplicates_and_dot() {
    assert_eq!(
        normalise_focus_args(&strings(&["src/", "lib", "src", "."])),
        Ok(strings(&["src", "lib", "src", "."]))
    );
    assert_eq!(normalise_focus_args(&[]), Ok(vec![]));
}

#[test]
fn the_first_bad_value_is_the_error() {
    assert_eq!(
        normalise_focus_args(&strings(&["src", "/abs", ".."])),
        Err(FocusArgError(
            "--focus /abs is an absolute path; give a directory relative to the repository root"
                .into()
        )),
    );
}

#[test]
fn more_than_the_cap_is_refused_naming_the_count() {
    let many: Vec<String> = (0..=MAX_FOCUS_ENTRIES).map(|i| format!("d{i}")).collect();
    assert_eq!(
        normalise_focus_args(&many),
        Err(FocusArgError(
            "--focus was given 65 times; at most 64 are allowed".into()
        )),
    );
    assert!(normalise_focus_args(&many[..MAX_FOCUS_ENTRIES]).is_ok());
}
