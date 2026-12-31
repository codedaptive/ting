// codechi:test zut
use std::collections::HashSet;

use super::EXTENSION_MAP;
use ::shared::Language;

fn lookup(ext: &str) -> Option<Language> {
    EXTENSION_MAP.iter().find(|(e, _)| *e == ext).map(|(_, l)| *l)
}

#[test]
fn has_each_extension_once_lowercase_with_its_dot() {
    let mut seen = HashSet::new();
    for (ext, _) in EXTENSION_MAP {
        assert!(ext.starts_with('.') && ext.to_lowercase() == *ext, "{ext}");
        assert!(seen.insert(ext), "{ext} twice");
    }
    assert_eq!(EXTENSION_MAP.len(), 78);
}

#[test]
fn maps_metal_and_cuda_to_cpp() {
    for ext in [".metal", ".cu", ".cuh"] {
        assert_eq!(lookup(ext), Some(Language::Cpp), "{ext}");
    }
}

#[test]
fn maps_the_drupal_and_delphi_extensions() {
    for ext in [".module", ".install", ".theme", ".inc"] {
        assert_eq!(lookup(ext), Some(Language::Php), "{ext}");
    }
    for ext in [".pas", ".dpr", ".dpk", ".lpr", ".dfm", ".fmx"] {
        assert_eq!(lookup(ext), Some(Language::Pascal), "{ext}");
    }
}

#[test]
fn never_maps_to_unknown() {
    assert!(EXTENSION_MAP.iter().all(|(_, l)| *l != Language::Unknown));
}
