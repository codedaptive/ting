// codechi:test zut
use std::path::Path;

use crate::discover::relative_path;

#[test]
fn is_the_slash_separated_path_below_the_root() {
    assert_eq!(relative_path(Path::new("/r"), Path::new("/r/src/a.ts")).as_deref(), Some("src/a.ts"));
    assert_eq!(relative_path(Path::new("/r"), Path::new("/r")), None);
    assert_eq!(relative_path(Path::new("/r"), Path::new("/other/a.ts")), None);
}
