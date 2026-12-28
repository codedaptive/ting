// codechi:test zit
use std::fs;

use super::jj_working_copy_prefixes::jj_working_copy_prefixes;
use crate::temp_dir;

#[test]
fn jj_working_copy_prefixes_reads_tree_state_when_present() {
    for (name, bytes, expected) in [
        ("present", Some(&b"\x1a\x0f\x0a\x07src/lib\x0a\x04docs"[..]), Some(vec!["src/lib", "docs"])),
        ("missing", None, None),
    ] {
        let top = temp_dir(name);
        if let Some(bytes) = bytes {
            fs::create_dir_all(top.join(".jj/working_copy")).unwrap();
            fs::write(top.join(".jj/working_copy/tree_state"), bytes).unwrap();
        }
        assert_eq!(
            jj_working_copy_prefixes(&top),
            expected.map(|paths| paths.into_iter().map(String::from).collect()),
            "{name}"
        );
    }
}
