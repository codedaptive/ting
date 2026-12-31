// codechi:test zut
//! Static imports of fork `name-matcher.ts:5046-5064`, read for one member as at 5004.

use super::java_static_import_owners::java_static_import_owners;
use std::collections::HashSet;

fn owners(names: &[&str]) -> HashSet<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn a_wildcard_import_names_its_owner_for_any_member() {
    let text = "package p;\nimport static org.junit.Assert.*;\n";
    assert_eq!(java_static_import_owners(text, "fail"), owners(&["Assert"]));
    assert_eq!(java_static_import_owners(text, "anything"), owners(&["Assert"]));
}

#[test]
fn a_member_import_names_its_owner_for_that_member_only() {
    let text = "import static org.mockito.Mockito.verify;\n";
    assert_eq!(java_static_import_owners(text, "verify"), owners(&["Mockito"]));
    assert_eq!(java_static_import_owners(text, "eq"), owners(&[]));
}

#[test]
fn spaces_around_the_last_dot_and_indentation_are_allowed() {
    let text = "  import  static a.b.Owner . *  ;\n\timport static c.Other.m;\n";
    assert_eq!(java_static_import_owners(text, "m"), owners(&["Owner", "Other"]));
}

#[test]
fn plain_imports_unterminated_lines_and_comments_name_nothing() {
    let text = "import org.junit.Assert;\nimport static a.b.Owner.*\n// import static c.D.*;\n";
    assert_eq!(java_static_import_owners(text, "fail"), owners(&[]));
}

#[test]
fn an_owner_without_a_package_is_its_own_name() {
    assert_eq!(java_static_import_owners("import static Owner.*;", "x"), owners(&["Owner"]));
}
