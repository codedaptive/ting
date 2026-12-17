// codechi:test rit
//! Fork `name-matcher.ts:5235-5245`: `dartImportPrefixOf`.

use super::dart_import_prefix_of::dart_import_prefix_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn prefix(line: &str, column: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/main.dart", &format!("// head\n{line}\n"));
    let mut r = uref("caller", "Report", EdgeKind::References.into(), "lib/main.dart", Language::Dart, 2);
    r.column = column;
    dart_import_prefix_of(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_the_identifier_before_the_dot_is_the_prefix() {
    assert_eq!(prefix("p.Report value;", 2).as_deref(), Some("p"));
    assert_eq!(prefix("final x = kit . Report();", 16).as_deref(), Some("kit"));
}

#[test]
fn dart_a_column_off_the_name_falls_back_to_its_first_whole_word() {
    assert_eq!(prefix("ReportX y = p.Report();", 0).as_deref(), Some("p"));
}

#[test]
fn dart_no_dot_before_the_name_is_no_prefix() {
    assert_eq!(prefix("Report value;", 0), None);
    assert_eq!(prefix("List<Report> value;", 5), None);
}
