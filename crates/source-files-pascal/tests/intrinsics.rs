use source_model::pascal::is_pascal_system_name;

#[test]
fn intrinsics_sysutils_routines_and_typecast_types_are_system_names() {
    for name in [
        "abs",
        "writeln",
        "sizeof",
        "inttostr",
        "freeandnil",
        "pointer",
        "integer",
        "wordbool",
    ] {
        assert!(is_pascal_system_name(name), "{name}");
    }
}

#[test]
fn a_name_not_lowercased_or_not_listed_is_not_a_system_name() {
    for name in ["WriteLn", "Integer", "tstringlist", "work", "", "writeln "] {
        assert!(!is_pascal_system_name(name), "{name:?}");
    }
}
