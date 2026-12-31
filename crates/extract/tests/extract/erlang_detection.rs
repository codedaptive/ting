// codechi:test rit
//! `extraction.test.ts` "Language detection": `.erl` and `.hrl` paths are detected as Erlang source files
//! by `crates/source-files/src/language/extension_map.rs`, guarding the detection surface Erlang extraction depends on.

use ::source_files::detect_language;
use ::source_files::is_source_file;
use ::shared::Language;

#[test]
fn erlang_is_detected_and_its_files_are_source_files() {
    assert_eq!(detect_language("apps/app/src/foo.erl", None, None, None), Language::Erlang);
    assert_eq!(detect_language("include/foo.hrl", None, None, None), Language::Erlang);
    assert!(is_source_file("apps/app/src/foo.erl", None, None));
    assert!(is_source_file("include/foo.hrl", None, None));
}
