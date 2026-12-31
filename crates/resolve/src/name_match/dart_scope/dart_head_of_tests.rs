// codechi:test rit
//! Fork `name-matcher.ts:6185-6209`: a Dart declaration head's supertypes and whether it is an extension.

use super::dart_head::DartHead;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn head(source: &str, end_line: u32) -> DartHead {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.dart", source);
    let mut decl = node("t", NodeKind::Class, "T", "T", "a.dart", Language::Dart, 2);
    decl.end_line = end_line;
    DartHead::of(&decl, &ctx)
}

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn reads_extends_with_and_implements() {
    let found = head("// x\nclass MyCubit extends Cubit<int> with Mixin implements Api, Other {\n}\n", 3);
    assert_eq!(found, DartHead { supers: names(&["Cubit", "Mixin", "Api", "Other"]), extension: false });
}

#[test]
fn drops_comments_and_type_parameters_spread_over_lines() {
    let src = "\nclass $El< // a comment\n  N extends $Notifier<V>, /* x */ V\n> extends $ClassEl<N> with WithFuture<V> {\n";
    assert_eq!(head(src, 5).supers, names(&["$ClassEl", "WithFuture"]));
}

#[test]
fn reads_a_mixin_application() {
    assert_eq!(head("\nclass A = B with C;\nclass D extends E {}\n", 3).supers, names(&["B", "C"]));
}

#[test]
fn an_extension_sits_on_its_type() {
    assert_eq!(head("\nextension Req on AnyNotifier<int> {\n", 3), DartHead { supers: names(&["AnyNotifier"]), extension: true });
}

#[test]
fn an_extension_type_is_no_extension() {
    let found = head("\nextension type Id(int v) implements Object {\n", 3);
    assert_eq!(found, DartHead { supers: names(&["Object"]), extension: false });
}

#[test]
fn a_type_without_a_clause_has_no_supertypes() {
    assert_eq!(head("\nclass A {\n", 3), DartHead::default());
}

#[test]
fn the_head_stops_at_the_declarations_last_line() {
    assert!(head("\nclass A\n  extends B {\n", 2).supers.is_empty());
}
