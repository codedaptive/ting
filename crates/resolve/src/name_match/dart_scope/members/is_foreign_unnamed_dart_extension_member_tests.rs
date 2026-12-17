// codechi:test rit
use super::is_foreign_unnamed_dart_extension_member;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_foreign_unnamed_extension_member() {
    let dart = |id: &str, kind, qn: &str, file: &str, line| node(id, kind, "run", qn, file, Language::Dart, line);
    let unnamed = dart("unnamed", NodeKind::Method, "Anon::run", "lib/part.dart", 3);
    let named = dart("named", NodeKind::Method, "Named::run", "x.dart", 2);
    let class = dart("class", NodeKind::Method, "Box::run", "box.dart", 2);
    let mut ctx = context_of(vec![
        dart("anon", NodeKind::Class, "Anon", "lib/part.dart", 2), unnamed.clone(),
        dart("ext", NodeKind::Class, "Named", "x.dart", 1), named.clone(),
        dart("box", NodeKind::Class, "Box", "box.dart", 1), class.clone(),
    ]);
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", "part 'part.dart';\n");
    ctx.add_file("lib/part.dart", "part of 'main.dart';\nextension on A {\n  void run() {}\n}\n");
    ctx.add_file("x.dart", "extension Named on A {\n  void run() {}\n}\n");
    ctx.add_file("box.dart", "class Box {\n  void run() {}\n}\n");
    ctx.add_file("other.dart", "void f() {}\n");
    let rows = [
        ("unnamed extension, another library", &unnamed, "other.dart", true),
        ("unnamed extension, same file", &unnamed, "lib/part.dart", false),
        ("unnamed extension, same library", &unnamed, "lib/main.dart", false),
        ("named extension", &named, "other.dart", false),
        ("class method", &class, "other.dart", false),
    ];
    let memo = ExactNameMemo::default();
    for (case, method, from, want) in rows {
        assert_eq!(is_foreign_unnamed_dart_extension_member(method, from, &ctx, &memo), want, "{case}");
    }
}
