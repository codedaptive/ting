// codechi:test zit
use std::ffi::OsString;
use std::path::PathBuf;

use super::{BuilderClientOptions, BuilderClientTimings};

#[test]
fn the_builder_subcommand_of_the_given_program() {
    let options = BuilderClientOptions::new("/usr/local/bin/tessera");
    assert_eq!(options.program, PathBuf::from("/usr/local/bin/tessera"));
    assert_eq!(options.args, vec![OsString::from("builder")]);
    assert!(options.envs.is_empty());
    assert_eq!(options.timings, BuilderClientTimings::default());
}
