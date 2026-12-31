//! Test support: a record written by hand, so a test can check an operation leaves its bytes as they were.

use super::root_string::root_string;
use super::{record_path, registry_dir};
use std::fs;
use std::path::Path;

pub fn write_hand_record(state: &Path, root: &Path, flags: u32) -> Vec<u8> {
    let canonical = root_string(root);
    let text = format!(
        "{{ \"root\": {}, \"commonDir\": \"/repo.git\", \"flags\": {flags}, \"registeredAt\": \"2001-02-03T04:05:06Z\" }}\n\n",
        serde_json::to_string(&canonical).unwrap()
    );
    fs::create_dir_all(registry_dir(state)).unwrap();
    fs::write(record_path(state, &canonical), &text).unwrap();
    text.into_bytes()
}
