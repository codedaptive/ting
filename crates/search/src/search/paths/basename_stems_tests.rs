// codechi:test zut
//! `basename_stems`.

use super::basename_stems::basename_stems;

#[test]
fn maps_hyphenated_basename_stems_to_their_paths() {
    let paths: Vec<String> = [
        "src/a/user-profile.tsx",
        "src\\b\\user-profile.tsx",
        "src/a-b.module.scss",
        "scripts/pre-commit",
        "src/plain.ts",
        "src/.-x",
    ]
    .iter()
    .map(|p| p.to_string())
    .collect();
    let stems = basename_stems(&paths);
    assert_eq!(
        stems["user-profile"],
        vec!["src/a/user-profile.tsx", "src\\b\\user-profile.tsx"]
    );
    assert_eq!(stems["a-b.module"], vec!["src/a-b.module.scss"]);
    assert_eq!(stems["pre-commit"], vec!["scripts/pre-commit"]);
    assert_eq!(stems[".-x"], vec!["src/.-x"]);
    assert!(!stems.contains_key("plain"));
}
