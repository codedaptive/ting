// codechi:test rit
use super::match_dart_member_read;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// `Box` declares getter `area`, `Shape` getter `style`, `Config` static getter `instance`; `Holder` has a `Box`
/// field `box` and reads from line 3.
fn project() -> MemoryContext {
    let dart = |id: &str, kind, name: &str, qn: &str, file: &str, line| node(id, kind, name, qn, file, Language::Dart, line);
    let mut ctx = context_of(vec![
        dart("box", NodeKind::Class, "Box", "Box", "box.dart", 1),
        dart("area", NodeKind::Method, "area", "Box::area", "box.dart", 2),
        dart("shape", NodeKind::Class, "Shape", "Shape", "shape.dart", 1),
        dart("style", NodeKind::Method, "style", "Shape::style", "shape.dart", 2),
        dart("config", NodeKind::Class, "Config", "Config", "config.dart", 1),
        dart("instance", NodeKind::Method, "instance", "Config::instance", "config.dart", 2),
        dart("holder", NodeKind::Class, "Holder", "Holder", "holder.dart", 1),
        dart("f", NodeKind::Method, "f", "Holder::f", "holder.dart", 3),
    ]);
    ctx.add_file("box.dart", "class Box {\n  int get area => 1;\n}\n");
    ctx.add_file("shape.dart", "class Shape {\n  String get style => '';\n}\n");
    ctx.add_file("config.dart", "class Config {\n  static Config get instance => Config();\n}\n");
    ctx.add_file("holder.dart", "class Holder {\n  final Box box;\n  int f() => box.area + box.style + Config.instance;\n}\n");
    ctx
}

#[test]
fn zut_member_read_answers() {
    type Answer = Option<Option<(String, f64, ResolvedBy, Option<EdgeKind>)>>;
    let getter = |id: &str| Some(Some((id.to_string(), 0.9, ResolvedBy::InstanceMethod, Some(EdgeKind::Calls))));
    let rows: [(&str, &str, Language, EdgeKind, Answer); 7] = [
        ("getter on the field's type", "box.area", Language::Dart, EdgeKind::References, getter("area")),
        ("static getter on a project type", "Config.instance", Language::Dart, EdgeKind::References, getter("instance")),
        ("field read, another class's getter", "box.style", Language::Dart, EdgeKind::References, Some(None)),
        ("no getter of the name", "box.size", Language::Dart, EdgeKind::References, Some(None)),
        ("three parts", "a.box.area", Language::Dart, EdgeKind::References, None),
        ("not a references ref", "box.area", Language::Dart, EdgeKind::Calls, None),
        ("not Dart", "box.area", Language::Typescript, EdgeKind::References, None),
    ];
    let ctx = project();
    for (case, name, language, kind, want) in rows {
        let r = uref("f", name, kind.into(), "holder.dart", language, 3);
        let got = match_dart_member_read(&r, &ctx, &ExactNameMemo::default())
            .map(|a| a.map(|m| (m.target_node_id, m.confidence, m.resolved_by, m.edge_kind)));
        assert_eq!(got, want, "{case}");
    }
}
