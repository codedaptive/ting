// codechi:test zut
use super::pascal_system_names::{is_pascal_system_name, PASCAL_SYSTEM_NAMES};

// pascal-system.ts:10-31: 154 names, one of each.
#[test]
fn the_list_has_the_forks_154_names_once_each() {
    let unique: std::collections::HashSet<_> = PASCAL_SYSTEM_NAMES.iter().collect();
    assert_eq!(PASCAL_SYSTEM_NAMES.len(), 154);
    assert_eq!(unique.len(), 154);
}

// One name from each of the fork's three groups, and its first and last entries.
#[test]
fn intrinsics_sysutils_routines_and_typecast_types_are_system_names() {
    for name in ["abs", "writeln", "sizeof", "inttostr", "freeandnil", "pointer", "integer", "wordbool"] {
        assert!(is_pascal_system_name(name), "{name}");
    }
}

// The set holds lowercased names; the caller lowers (the fork's tree-sitter.ts:9523).
#[test]
fn a_name_not_lowercased_or_not_listed_is_not_a_system_name() {
    for name in ["WriteLn", "Integer", "tstringlist", "work", "", "writeln "] {
        assert!(!is_pascal_system_name(name), "{name:?}");
    }
}
