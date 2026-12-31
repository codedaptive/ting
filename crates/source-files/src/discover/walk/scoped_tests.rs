// codechi:test zut
use std::path::Path;

use super::scoped::Scoped;
use crate::discover::defaults_only_ignore;
use ::shared::GitignoreRules;

#[test]
fn zut_scoped_matchers_only_ignore_paths_under_their_folder() {
    let matchers = [
        Scoped::Default("app".into(), defaults_only_ignore()),
        Scoped::Rules("app/src".into(), GitignoreRules::from_lines(&["gen/", "*.localrule"])),
    ];
    for (path, directory, expected) in [
        ("app/node_modules", true, true),
        ("other/node_modules", true, false),
        ("app/src/gen", true, true),
        ("app/src/gen", false, false),
        ("app/src/cache.localrule", false, true),
        ("app/cache.localrule", false, false),
    ] {
        assert_eq!(Scoped::is_ignored(Path::new(path), directory, &matchers), expected, "{path} {directory}");
    }
}
