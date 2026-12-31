// codechi:test zut
use super::last_dot_extension::last_dot_extension;

#[test]
fn is_the_lowercased_tail_from_the_last_dot() {
    assert_eq!(last_dot_extension("src/A.TS").as_deref(), Some(".ts"));
    assert_eq!(last_dot_extension("build.gradle.kts").as_deref(), Some(".kts"));
    assert_eq!(last_dot_extension(".gitignore").as_deref(), Some(".gitignore"));
    assert_eq!(last_dot_extension("dir.v2/Makefile").as_deref(), Some(".v2/makefile"));
    assert_eq!(last_dot_extension("Makefile"), None);
}
