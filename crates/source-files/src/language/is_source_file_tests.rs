// codechi:test zut
use std::collections::HashMap;

use super::is_source_file;
use ::shared::Language;

#[test]
fn answers_from_the_extension_map() {
    for path in [
        "Renderer/Shaders.metal",
        "csrc/flash_attn/softmax.cu",
        "include/block_reduce.cuh",
        "default.nix",
        "src/A.TS",
        "src/myapp.app.src",
        "ebin/myapp.app",
        "conf/routes",
    ] {
        assert!(is_source_file(path, None, None), "{path}");
    }
    for path in ["legacy/module.src", "README", "styles.css", "data.json"] {
        assert!(!is_source_file(path, None, None), "{path}");
    }
}

#[test]
fn counts_an_override_extension() {
    let overrides: HashMap<String, Language> = [(".jsm".to_string(), Language::Javascript)].into();
    assert!(is_source_file("lib/a.jsm", Some(&overrides), None));
    assert!(!is_source_file("lib/a.jsm", None, None));
}
