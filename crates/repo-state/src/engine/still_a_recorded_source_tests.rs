// codechi:test zut
use super::still_a_recorded_source::still_a_recorded_source;
use crate::temp_dir;

#[test]
fn requires_a_record_and_a_current_source_file() {
    let root = temp_dir("still-a-recorded-source");
    std::fs::write(root.join("script"), "print('hi')\n").unwrap();
    std::fs::write(root.join("kept"), "#!/usr/bin/env python3\nprint('hi')\n").unwrap();
    for (path, has_record, expected) in [
        ("a.rs", true, true),
        ("a.rs", false, false),
        ("script", true, false),
        ("kept", true, true),
    ] {
        assert_eq!(
            still_a_recorded_source(&root, path, has_record),
            expected,
            "{path}, has_record={has_record}"
        );
    }
}
