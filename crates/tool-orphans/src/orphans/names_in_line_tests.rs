// codechi:test zut
use super::names_in_line::names_in_line;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

#[test]
fn whole_word_names_are_found_once_each_in_first_match_order() {
    let batch = names(&["foo", "bar"]);
    assert_eq!(names_in_line("bar foo(bar) foo", &batch), ["bar", "foo"]);
}

#[test]
fn identifier_neighbours_on_either_side_block_a_match() {
    let batch = names(&["run"]);
    for line in ["rerun", "runs", "_run", "$run", "érun", "run1"] {
        assert!(names_in_line(line, &batch).is_empty(), "{line:?}");
    }
    assert_eq!(names_in_line("foo_run run", &batch), ["run"]);
}

#[test]
fn a_shorter_alternative_that_fails_the_boundary_gives_way_to_a_longer_one() {
    let batch = names(&["a", "ab"]);
    assert_eq!(names_in_line("ab", &batch), ["ab"]);
    assert_eq!(names_in_line("a ab", &batch), ["a", "ab"]);
}
