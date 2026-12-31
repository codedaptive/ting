// codechi:test zut
use super::parse_mapping_paths::parse_mapping_paths;
use std::collections::HashMap;

fn paths(args: &str, consts: &[(&str, &str)]) -> Vec<String> {
    let consts: HashMap<String, String> = consts.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    parse_mapping_paths(args, &consts)
}

// Fork java.ts:541,558: no path attribute at all is `[""]`, the mapping inheriting its prefix.
#[test]
fn zut_no_path_attribute_inherits_the_prefix() {
    assert_eq!(paths("", &[]), [""]);
    assert_eq!(paths("produces = \"application/json\", method = RequestMethod.GET", &[]), [""]);
}

// Fork java.ts:547-556; frameworks.test.ts:1019-1035: `value`, `path` and bare values, Java and Kotlin arrays.
#[test]
fn zut_value_path_and_bare_arguments_give_their_strings() {
    assert_eq!(paths("\"/a\"", &[]), ["/a"]);
    assert_eq!(paths("'/s'", &[]), ["/s"]);
    assert_eq!(paths("value = {\"/x\", \"/y\"}, method = RequestMethod.GET", &[]), ["/x", "/y"]);
    assert_eq!(paths("path = [\"/k\", '/l']", &[]), ["/k", "/l"]);
    assert_eq!(paths("consumes = {\"a/b\"}, path = \"/{id}\"", &[]), ["/{id}"]);
}

// Fork java.ts:552,558: an empty array inherits the prefix; repeats are dropped, first kept.
#[test]
fn zut_empty_array_and_repeated_paths() {
    assert_eq!(paths("value = {}", &[]), [""]);
    assert_eq!(paths("{\"/b\", \"/a\", \"/b\"}", &[]), ["/b", "/a"]);
}

// Fork java.ts:554; frameworks.test.ts:1037-1064: a name is looked up by its last dotted part; an unknown one
// gives nothing, so a mapping of only unknown names has no paths at all.
#[test]
fn zut_constant_names_resolve_by_last_part_or_drop() {
    let consts = [("PATH", "/error")];
    assert_eq!(paths("ErrorHandler.PATH", &consts), ["/error"]);
    assert_eq!(paths("path = {PATH, External.MISSING, \"/x\"}", &consts), ["/error", "/x"]);
    assert!(paths("MISSING", &consts).is_empty());
}

// Fork java.ts:553: the `(?=,|$)` lookahead; an entry with trailing text is no path, and the scan resumes.
#[test]
fn zut_entry_not_followed_by_comma_or_end_is_skipped() {
    assert_eq!(paths("{\"/a\" x, \"/b\"}", &[]), ["/b"]);
    assert_eq!(paths("{\"/a\" , \"/c\" }", &[]), ["/a", "/c"]);
}
