//! Pure compilation database include-directory parsing.

use resolve_base_config::read_compile_db_include_dirs;
use std::path::Path;

// import-resolver.ts:1740-1778
#[test]
fn include_flags_resolve_under_the_entry_directory() {
    {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I../include"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
    }
    {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I","../inc","-isystem","../vendor"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["inc".into(), "vendor".into()]));
    }
    {
    let json = r#"[{"arguments":["cc","-Iinclude"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
    }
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
fn invalid_databases_are_rejected() {
    {
    assert_eq!(read_compile_db_include_dirs("[{", Path::new("/project")), None);
    }
    {
    assert_eq!(read_compile_db_include_dirs("{}", Path::new("/project")), None);
    }
    {
    assert_eq!(read(r#"[{"arguments":["cc","-Iinc"]},null]"#), None);
    }
    {
    assert_eq!(read(r#"[{"arguments":["cc",7,"-Iinc"]}]"#), None);
    }
    {
    assert_eq!(read(r#"[{"arguments":["cc","-I",3]}]"#), None);
    assert_eq!(read(r#"[{"arguments":["cc","-I",null,"-Iinc"]}]"#), Some(vec!["inc".into()]));
    }
}

fn read(json: &str) -> Option<Vec<String>> {
    read_compile_db_include_dirs(json, Path::new("/project"))
}

// import-resolver.ts:1763-1771: a truthy non-string directory after `-I` reaches `path.isAbsolute`, which throws; a
// falsy one is skipped.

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
