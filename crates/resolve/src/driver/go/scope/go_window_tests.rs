// codechi:test zut
use super::go_window;

#[test]
fn clamps_to_the_text() {
    assert_eq!(go_window("abcdef", 2, 4), "cd");
    assert_eq!(go_window("abcdef", 4, 100), "ef");
    assert_eq!(go_window("abc", 10, 20), "");
    assert_eq!(go_window("abc", 2, 1), "");
}

#[test]
fn moves_inward_off_a_split_character() {
    // "aé b": é is bytes 1..3.
    assert_eq!(go_window("aé b", 2, 5), " b");
    assert_eq!(go_window("aé b", 0, 2), "a");
}
