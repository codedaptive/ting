// codechi:test zut
use super::default_state_dir;
use std::path::Path;

#[test]
fn zut_no_xdg_uses_home() {
    assert_eq!(default_state_dir(None, Path::new("/home/u")), Path::new("/home/u/.local/state/ccting"));
}

#[test]
fn zut_empty_xdg_uses_home() {
    assert_eq!(default_state_dir(Some(""), Path::new("/home/u")), Path::new("/home/u/.local/state/ccting"));
}

#[test]
fn zut_relative_xdg_uses_home() {
    assert_eq!(default_state_dir(Some("rel/x"), Path::new("/home/u")), Path::new("/home/u/.local/state/ccting"));
}

#[test]
fn zut_absolute_xdg_is_used_without_canonicalization() {
    assert_eq!(default_state_dir(Some("/abs/x"), Path::new("/home/u")), Path::new("/abs/x/ccting"));
    assert_eq!(default_state_dir(Some("/abs/../x"), Path::new("/home/u")), Path::new("/abs/../x/ccting"));
}
