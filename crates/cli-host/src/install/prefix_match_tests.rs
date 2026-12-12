use super::prefix_match::prefix_match;
use std::path::{Path, PathBuf};

#[test]
fn zut_prefix_match_requires_whole_path_components() {
    let prefixes = [
        ("/opt/homebrew", PathBuf::from("/opt/homebrew")),
        ("/usr/local", PathBuf::from("/usr/local")),
        ("/home/linuxbrew/.linuxbrew", PathBuf::from("/home/linuxbrew/.linuxbrew")),
    ];
    let resolved_prefix = [("/usr/local", PathBuf::from("/private/usr/local"))];
    for (name, path, candidates, expected) in [
        ("homebrew", "/opt/homebrew/bin/ccting", &prefixes[..], Some("/opt/homebrew")),
        ("local", "/usr/local/bin/ccting", &prefixes[..], Some("/usr/local")),
        ("linuxbrew", "/home/linuxbrew/.linuxbrew/bin/ccting", &prefixes[..], Some("/home/linuxbrew/.linuxbrew")),
        ("local sibling", "/usr/localx/bin/ccting", &prefixes[..], None),
        ("homebrew sibling", "/opt/homebrewed/bin/ccting", &prefixes[..], None),
        ("linuxbrew sibling", "/home/linuxbrew/.linuxbrewx/bin/ccting", &prefixes[..], None),
        ("unrelated", "/home/user/ccting", &prefixes[..], None),
        ("resolved label", "/private/usr/local/bin/ccting", &resolved_prefix[..], Some("/usr/local")),
    ] {
        assert_eq!(prefix_match(Path::new(path), candidates), expected, "{name}");
    }
}
