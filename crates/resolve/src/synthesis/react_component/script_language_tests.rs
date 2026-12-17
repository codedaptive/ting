// codechi:test zut
use super::script_language::script_language;
use ::shared::Language;

// 4fdda779 frameworks/react.ts:2065-2067.

#[test]
fn tsx_file() {
    assert_eq!(script_language("src/App.tsx"), Language::Tsx);
}

#[test]
fn typescript_files() {
    assert_eq!(script_language("src/a.ts"), Language::Typescript);
    assert_eq!(script_language("src/a.mts"), Language::Typescript);
    assert_eq!(script_language("src/a.cts"), Language::Typescript);
    assert_eq!(script_language("src/a.d.ts"), Language::Typescript);
}

#[test]
fn jsx_file() {
    assert_eq!(script_language("src/App.jsx"), Language::Jsx);
}

#[test]
fn anything_else_is_javascript() {
    assert_eq!(script_language("src/a.js"), Language::Javascript);
    assert_eq!(script_language("src/A.vue"), Language::Javascript);
    assert_eq!(script_language("src/a.TS"), Language::Javascript);
}
