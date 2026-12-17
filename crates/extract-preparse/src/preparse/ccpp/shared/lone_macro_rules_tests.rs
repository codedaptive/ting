// codechi:test zut
use super::LoneMacroRules;

fn sorted(units: &[u8]) -> Vec<u8> {
    let mut units = units.to_vec();
    units.sort_unstable();
    units
}

#[test]
fn zut_c_rules_are_the_forks_c_lone_macros() {
    assert_eq!(sorted(LoneMacroRules::C.next_code), b"#_{}~".to_vec());
    assert!(!LoneMacroRules::C.keeps_sole_statement);
}

#[test]
fn zut_objc_rules_add_the_directive_sign_and_keep_sole_statements() {
    assert_eq!(sorted(LoneMacroRules::OBJC.next_code), b"#@_{}~".to_vec());
    assert!(LoneMacroRules::OBJC.keeps_sole_statement);
}
