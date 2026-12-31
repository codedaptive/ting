// codechi:test zit
//! Tests of identity_of: real directories in a temp root, so in the integration group.

use std::fs;
use std::io::ErrorKind;

use super::identity_of::identity_of;
use super::same_identity::same_identity;
use crate::git::temp_dir;

mod integration {
    use super::*;

    #[test]
    fn identity_of_names_the_directory() {
        let dir = temp_dir("identity-of");
        for folder in ["a", "b"] {
            fs::create_dir(dir.join(folder)).unwrap();
        }
        let a = identity_of(&dir.join("a")).unwrap().unwrap();
        let a_dot = identity_of(&dir.join("a").join(".")).unwrap().unwrap();
        let b = identity_of(&dir.join("b")).unwrap().unwrap();
        assert!(same_identity(&a, &a_dot), "a and a/. are one directory");
        assert!(!same_identity(&a, &b), "a and b are different directories");
        let missing = identity_of(&dir.join("gone")).unwrap_err();
        assert_eq!(missing.kind(), ErrorKind::NotFound, "a missing path");
    }
}
