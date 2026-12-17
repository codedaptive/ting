// codechi:test zit
//! Fork `dart-libraries.ts:316-338`: `readDartDirectives`.

use super::dart_part_of::DartPartOf;
use super::read_dart_directives::read_dart_directives;

#[test]
fn dart_reads_the_head_past_script_tag_comments_and_metadata() {
    let source = "#!/usr/bin/env dart\n// c\n@TestOn('vm')\nlibrary app;\nimport 'a.dart';\nexport 'b.dart';\n\
                  part 'c.dart';\nvoid main() {}\nimport 'late.dart';\n";
    let directives = read_dart_directives(source);
    assert_eq!(directives.library_name.as_deref(), Some("app"));
    assert_eq!(directives.imports.len(), 1);
    assert_eq!(directives.imports[0].uris, vec!["a.dart".to_owned()]);
    assert_eq!(directives.exports[0].uris, vec!["b.dart".to_owned()]);
    assert_eq!(directives.parts, vec!["c.dart".to_owned()]);
}

#[test]
fn dart_a_part_reads_its_part_of() {
    assert_eq!(read_dart_directives("part of 'main.dart';\n").part_of, Some(DartPartOf::Uri("main.dart".into())));
}

#[test]
fn dart_a_function_named_part_ends_the_head() {
    assert!(read_dart_directives("part(x) { }\nimport 'a.dart';\n").imports.is_empty());
}
