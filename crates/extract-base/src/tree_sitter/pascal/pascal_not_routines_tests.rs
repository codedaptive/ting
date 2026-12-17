// codechi:test zut
use super::is_pascal_not_routine;

// tree-sitter.ts:780: the set, lowercased; the caller lowercases.
#[test]
fn the_forks_names_lowercased_and_nothing_else() {
    for name in ["self", "result", "true", "false", "nil", "exit", "break", "continue"] {
        assert!(is_pascal_not_routine(name), "{name}");
    }
    for name in ["Self", "inc", "halt", "", "selfish"] {
        assert!(!is_pascal_not_routine(name), "{name}");
    }
}
