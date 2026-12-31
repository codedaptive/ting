// codechi:test zit
use std::collections::HashMap;

use crate::discover::tally_skip;
use crate::discover::ScanSkipStats;

/// The counts left after tallying each path, in turn, into an empty map.
fn counted(paths: &[&str]) -> HashMap<String, usize> {
    let mut stats = ScanSkipStats::default();
    for &path in paths {
        tally_skip(Some(&mut stats), path);
    }
    stats.unsupported_by_extension
}

#[test]
fn splits_tallied_extensions_into_code_and_data() {
    let mut stats = ScanSkipStats::default();
    for path in ["a.move", "b.pl", "c.gz", "notes.txt", "Makefile", ".env"] {
        tally_skip(Some(&mut stats), path);
    }
    assert_eq!(stats.passed_over_code, 2);
    assert_eq!(stats.passed_over_data, 2);
    assert_eq!(stats.passed_over_code + stats.passed_over_data, stats.unsupported_by_extension.values().sum::<usize>());
}

#[test]
fn keys_each_file_by_its_lowercased_extension_with_the_dot() {
    assert_eq!(counted(&["A.MOVE", "b.move", "c.Move"]), HashMap::from([(".move".to_string(), 3)]));
}

#[test]
fn counts_only_the_final_suffix_of_a_name_with_several_dots() {
    assert_eq!(
        counted(&["x.tar.gz", "y.bak.pl"]),
        HashMap::from([(".gz".to_string(), 1), (".pl".to_string(), 1)])
    );
}

#[test]
fn a_dotfile_counts_only_when_it_has_a_second_dot() {
    assert!(counted(&[".bashrc", ".editorconfig"]).is_empty());
    assert_eq!(counted(&[".env.local"]), HashMap::from([(".local".to_string(), 1)]));
}

#[test]
fn a_trailing_dot_is_counted_under_the_key_dot() {
    assert_eq!(counted(&["notes."]), HashMap::from([(".".to_string(), 1)]));
}

#[test]
fn a_name_without_an_extension_adds_nothing() {
    assert!(counted(&["Makefile", "docs.v1/README", "dir.v1/x"]).is_empty());
}

#[test]
fn only_the_file_name_provides_the_extension_not_a_dotted_folder() {
    assert_eq!(counted(&["dir.v1/x.move"]), HashMap::from([(".move".to_string(), 1)]));
}

#[test]
fn each_call_adds_one_to_the_count_already_held() {
    let mut stats = ScanSkipStats::default();
    stats.unsupported_by_extension.insert(".move".to_string(), 4);
    tally_skip(Some(&mut stats), "a.move");
    assert_eq!(stats.unsupported_by_extension, HashMap::from([(".move".to_string(), 5)]));
}
