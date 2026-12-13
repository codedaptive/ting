//! A sandbox for one regression: the harness copied in, the fake adapter, the stand-in for the Rust steps and the
//! fake ccjin that runs it, a home folder and the fixture corpus cache. Returns the corpus commit the cache holds.
use std::fs;
use std::path::Path;

use super::build_corpus::build_corpus;
use super::copy_harness::copy_harness;
use super::install_fake_tool::install_fake_tool;

pub fn build_sandbox(root: &Path, scenarios: &[&str]) -> String {
    copy_harness(root, scenarios);
    install_fake_tool(root);
    fs::create_dir_all(root.join("home")).unwrap();
    build_corpus(root)
}
