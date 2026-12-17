// codechi:test zut
//! Pure compilation database include-directory parsing.

use super::read_compile_db_include_dirs::read_compile_db_include_dirs;
use std::path::Path;

// import-resolver.ts:1740-1778
#[test]
fn attached_i_is_relative_to_the_entry_directory() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I../include"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
}

// import-resolver.ts:1755-1778
#[test]
fn separated_i_and_isystem_flags_are_read() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I","../inc","-isystem","../vendor"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["inc".into(), "vendor".into()]));
}

// import-resolver.ts:1751-1755
#[test]
fn arguments_take_precedence_over_command() {
    let json = r#"[{"directory":"/project","arguments":["cc","-Iactual"],"command":"cc -Iignored"}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["actual".into()]));
}

// import-resolver.ts:1753-1755,1788-1822
#[test]
fn command_parses_quoted_include_directory() {
    let json = r#"[{"directory":"/project/build","command":"cc -I \"../header files\""}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["header files".into()]));
}

// import-resolver.ts:1753,1767-1777
#[test]
fn absent_directory_defaults_to_project_root() {
    let json = r#"[{"arguments":["cc","-Iinclude"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
}

// import-resolver.ts:1767-1777
#[test]
fn outside_system_and_root_itself_are_dropped() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I../../outside","-isystem","/usr/include","-I..","-I../inside"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["inside".into()]));
}

// import-resolver.ts:1751-1782
#[test]
fn directories_keep_first_occurrence_order_across_entries() {
    let json = r#"[{"directory":"/project","arguments":["cc","-Izeta","-Ialpha","-Izeta"]},{"directory":"/project/build","arguments":["cc","-I../alpha","-I../last"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["zeta".into(), "alpha".into(), "last".into()]));
}

// import-resolver.ts:1742-1749,1783-1785
#[test]
fn malformed_json_returns_none() {
    assert_eq!(read_compile_db_include_dirs("[{", Path::new("/project")), None);
}

// import-resolver.ts:1742-1749
#[test]
fn non_array_json_returns_none() {
    assert_eq!(read_compile_db_include_dirs("{}", Path::new("/project")), None);
}

fn read(json: &str) -> Option<Vec<String>> {
    read_compile_db_include_dirs(json, Path::new("/project"))
}

// import-resolver.ts:1753 reads `null.directory`, which throws; the catch at 1783-1785 answers null.
#[test]
fn a_null_entry_returns_none() {
    assert_eq!(read(r#"[{"arguments":["cc","-Iinc"]},null]"#), None);
}

// import-resolver.ts:1759 calls `arg.startsWith` on a number, which throws.
#[test]
fn a_number_among_the_arguments_returns_none() {
    assert_eq!(read(r#"[{"arguments":["cc",7,"-Iinc"]}]"#), None);
}

// import-resolver.ts:1763-1771: a truthy non-string directory after `-I` reaches `path.isAbsolute`, which throws; a
// falsy one is skipped.
#[test]
fn a_flag_directory_that_is_not_a_string_returns_none_when_truthy() {
    assert_eq!(read(r#"[{"arguments":["cc","-I",3]}]"#), None);
    assert_eq!(read(r#"[{"arguments":["cc","-I",null,"-Iinc"]}]"#), Some(vec!["inc".into()]));
}

// import-resolver.ts:1753,1769-1771: `entry.directory || projectRoot`; a truthy non-string one throws in
// `path.resolve` once a relative flag is read, and is never read for an absolute one.
#[test]
fn a_missing_or_falsy_directory_is_the_root_and_a_non_string_one_returns_none() {
    assert_eq!(read(r#"[{"directory":"","arguments":["cc","-Iinc"]}]"#), Some(vec!["inc".into()]));
    assert_eq!(read(r#"[{"directory":null,"arguments":["cc","-Iinc"]}]"#), Some(vec!["inc".into()]));
    assert_eq!(read(r#"[{"directory":5,"arguments":["cc","-Iinc"]}]"#), None);
    assert_eq!(read(r#"[{"directory":5,"arguments":["cc","-I/project/abs"]}]"#), Some(vec!["abs".into()]));
}

// import-resolver.ts:1753-1754: an entry that is not an object, or a non-string `command`, reads as no words and does
// not throw (`shlexSplit` of a number loops zero times).
#[test]
fn a_non_object_entry_or_a_non_string_command_names_nothing() {
    assert_eq!(read(r#"[5,"cc -Ix",{"command":42},{"arguments":["cc","-Iinc"]}]"#), Some(vec!["inc".into()]));
}

// import-resolver.ts:1754: a truthy `arguments` that is not an array hides `command`; a falsy one does not.
#[test]
fn only_a_falsy_arguments_lets_command_be_read() {
    assert_eq!(read(r#"[{"arguments":"x","command":"cc -Ifrom_command"}]"#), Some(vec![]));
    assert_eq!(read(r#"[{"arguments":null,"command":"cc -Ifrom_command"}]"#), Some(vec!["from_command".into()]));
}
