const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"cli\"\nversion = \"0.1.0\"\n",
    ),
    (
        "src/main.rs",
        "mod cli;\nmod names;\nmod slots;\nmod store;\nmod windows;\n\nfn main() {}\n",
    ),
    (
        "src/windows.rs",
        r#"pub enum Idi {
    Install,
}

impl From<Idi> for String {
    fn from(_e: Idi) -> Self {
        String::new()
    }
}

pub fn label() -> String {
    String::from(Idi::Install)
}
"#,
    ),
    (
        "src/names.rs",
        r#"use std::ffi::OsString;

pub struct Str;

impl From<Str> for OsString {
    fn from(_name: Str) -> Self {
        OsString::new()
    }
}

pub fn os_name(name: Str) -> OsString {
    OsString::from(name)
}
"#,
    ),
    (
        "src/cli.rs",
        r#"use std::ffi::OsString;

pub fn banner() -> String {
    String::from("dx")
}

pub fn arg() -> OsString {
    OsString::from("--release")
}
"#,
    ),
    (
        "src/store.rs",
        r#"pub trait Storage {
    fn iter(&self) -> usize;
}

pub struct Slot;

impl Storage for Vec<Slot> {
    fn iter(&self) -> usize {
        self.len()
    }
}
"#,
    ),
    // Storage in scope: its `iter`.
    (
        "src/slots.rs",
        r#"use crate::store::{Slot, Storage};

pub fn count(slots: Vec<Slot>) -> usize {
    slots.iter()
}
"#,
    ),
    // No Storage here: a Vec's own `iter`.
    (
        "tests/files.rs",
        r#"pub fn paths(files: Vec<String>) -> usize {
    files.iter().count()
}
"#,
    ),
];
