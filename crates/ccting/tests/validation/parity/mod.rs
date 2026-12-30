#![allow(dead_code)]
#![cfg(unix)]

mod cleanup;
mod done;
#[path = "../../parity/jin_ignored_paths.rs"]
mod jin_ignored_paths;
#[path = "../../parity/normalise_text.rs"]
mod normalise_text;
#[path = "../../parity/test_dir.rs"]
mod test_dir;
#[path = "../../parity/test_dir_drop.rs"]
mod test_dir_drop;
#[path = "../../parity/test_dir_new.rs"]
mod test_dir_new;
mod validation_check_paths_tests;

#[cfg(target_os = "macos")]
mod done_16_sh_tests;
