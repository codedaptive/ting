// codechi:test zut
//! `shared_dir_depth` counts shared leading directories.

use super::shared_dir_depth::shared_dir_depth;

#[test]
fn counts_the_shared_leading_directories() {
    assert_eq!(shared_dir_depth("a/b/c/x.ts", "a/b/d/y.ts"), 2);
    assert_eq!(shared_dir_depth("a/x.ts", "b/x.ts"), 0);
    assert_eq!(shared_dir_depth("a/b/x.ts", "a/b/x.ts"), 2);
    assert_eq!(shared_dir_depth("x.ts", "y.ts"), 0);
}
