// codechi:test zut
//! `is_js_family_file`.

use super::is_js_family_file::is_js_family_file;

#[test]
fn script_extensions_count() {
    for path in [
        "a.js",
        "a.ts",
        "a.jsx",
        "a.tsx",
        "a.mjs",
        "a.cjs",
        "a.mts",
        "a.cts",
        "dir/b.test.ts",
        "a.mtsx",
    ] {
        assert!(is_js_family_file(path), "{path}");
    }
}

#[test]
fn other_files_do_not() {
    for path in [
        "a.json",
        "a.vue",
        "a.d.ts.map",
        "ts",
        "a.cs",
        "a.ms",
        "a.svelte",
    ] {
        assert!(!is_js_family_file(path), "{path}");
    }
}
