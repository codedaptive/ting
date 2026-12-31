// codechi:test zut
//! `extensions_for`: the suffixes each language tries.

use super::extensions_for::extensions_for;
use ::shared::Language;

#[test]
fn typescript_tries_its_own_before_javascript_and_index_files_last() {
    let ts = extensions_for(Language::Typescript);
    assert_eq!(&ts[..3], [".ts", ".tsx", ".d.ts"]);
    assert_eq!(ts.last(), Some(&"/index.jsx"));
}

#[test]
fn javascript_comes_first_for_javascript_and_never_reads_declaration_files() {
    let js = extensions_for(Language::Javascript);
    assert_eq!(js[0], ".js");
    assert!(!js.contains(&".d.ts"));
}

#[test]
fn arkts_has_the_ohpm_entry_and_components_their_own_file_type() {
    assert!(extensions_for(Language::Arkts).contains(&"/Index.ets"));
    assert!(extensions_for(Language::Svelte).contains(&".svelte"));
    assert!(extensions_for(Language::Vue).contains(&"/index.vue"));
    assert!(extensions_for(Language::Astro).contains(&".astro"));
}

#[test]
fn a_language_not_read_here_has_none() {
    assert!(extensions_for(Language::Go).is_empty());
}

#[test]
fn c_and_cpp_try_a_header_first() {
    assert_eq!(extensions_for(Language::C)[0], ".h");
    assert_eq!(extensions_for(Language::Cpp)[0], ".h");
}

#[test]
fn zut_python_extensions() {
    // import-resolver.ts:73
    assert_eq!(extensions_for(Language::Python), &[".py", "/__init__.py"]);
}
