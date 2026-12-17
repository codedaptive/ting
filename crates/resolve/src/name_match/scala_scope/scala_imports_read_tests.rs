// codechi:test zit
//! Fork `name-matcher.ts:7900-7924`: a Scala file's wholesale, member and value imports.

use super::scala_imports::ScalaImports;

fn set(items: &[&str]) -> std::collections::HashSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn zut_a_bare_lower_case_root_is_a_value() {
    assert_eq!(ScalaImports::read("import builder._\n").values, set(&["builder"]));
}

#[test]
fn zut_an_import_with_a_trailing_comment_is_not_read() {
    assert_eq!(ScalaImports::read("import Utils._ // all\n"), ScalaImports::default());
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_value_roots_do_not_cross_talk() {
        let source = "val redder = 1; val red = 2\nimport red.opts._\nimport blue.tools._\n";
        assert_eq!(ScalaImports::read(source).values, set(&["opts"]));
        let other = "val blue = 1; val redder = 2\nimport red.opts._\nimport blue.tools._\n";
        assert_eq!(ScalaImports::read(other).values, set(&["tools"]));
    }

    #[test]
    fn zit_wildcard_imports_name_their_object() {
        let found = ScalaImports::read("import cats.syntax.Utils._\nimport sttp.client4.*\nimport Utils._\n");
        assert_eq!(found.owners, vec!["Utils", "client4"]);
        assert!(found.members.is_empty());
    }

    #[test]
    fn zit_braced_and_single_imports_name_members_renames_by_their_source_name() {
        let found = ScalaImports::read("import a.Obj.{x, y => z}\nimport a.Other.w\n");
        assert_eq!(found.members, set(&["Obj.x", "Obj.y", "Other.w"]));
        assert!(found.owners.is_empty());
    }

    #[test]
    fn zit_a_wildcard_inside_braces_is_wholesale() {
        let found = ScalaImports::read("import a.Obj.{x, _}\n");
        assert_eq!((found.owners, found.members), (vec!["Obj".to_owned()], set(&["Obj.x"])));
    }

    #[test]
    fn zit_an_import_rooted_at_a_declared_value_is_a_value_import() {
        let found = ScalaImports::read("val builder = new B\nimport builder._\nimport cfg.opts._\ndef f(cfg: C) = 1\n");
        assert_eq!(found.values, set(&["builder", "opts"]));
    }

    #[test]
    fn zit_a_lower_case_package_path_is_no_value() {
        let found = ScalaImports::read("import cats.syntax.all._\n");
        assert!(found.values.is_empty());
    }

    #[test]
    fn zit_a_val_declares_up_to_a_non_ascii_letter_as_the_forks_ascii_word_boundary_reads_it() {
        assert_eq!(ScalaImports::read("val builderé = new B\nimport builder.opts._\n").values, set(&["opts"]));
    }
}
