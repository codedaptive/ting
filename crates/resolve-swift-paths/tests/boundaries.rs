use resolve_language_fake::{call, graph_node};
use resolve_swift_paths::*;
use shared_model::{Language, NodeKind};

#[test]
fn path_spellings() {
    assert_eq!(blank_string_literals(r#""say \"hi\"" "open"#), r#""" "open"#);
    assert_eq!(strip_generic_args("X<A<B>>.Y<C>.Z<"), "X.Y.Z<");
    assert_eq!(written_path("A.B.A.x", "A").as_deref(), Some("A::B::A"));
    assert_eq!(written_path("AA.x", "A"), None);
    assert!(is_swift_type_path_call("Kit.Box.open"));
    for name in ["Self.Box.open", "Box.open", "kit.Box.open"] {
        assert!(!is_swift_type_path_call(name));
    }
    for kind in [NodeKind::Class, NodeKind::Struct, NodeKind::Interface, NodeKind::Enum,
                 NodeKind::Protocol, NodeKind::TypeAlias] {
        assert!(is_type_kind(kind));
    }
    assert!(!is_type_kind(NodeKind::Method));
}

#[test]
fn declaration_site() {
    let mut ty = graph_node("t", "P/Sources/Core/A.swift", Language::Swift);
    let mut member = ty.clone();
    assert!(declared_in(&member, &ty));
    member.end_line = 2;
    assert!(!declared_in(&member, &ty));
    ty.end_line = 2;
    member.file_path = "B.swift".into();
    assert!(!declared_in(&member, &ty));
    let lines = ["xx\"class\"".into(), "extension Box".into()];
    ty.start_column = 2;
    assert_eq!(head_text(&lines, &ty, 0), "\"class\"");
    assert_eq!(head_text(&[], &ty, 1), "");
    assert!(declares_extension(&lines, &ty));
    assert!(!declares_extension(&["xxclass X".into(), "extension Y".into()], &ty));
    assert_eq!(parent_path(&ty), Some("Box"));
    for qualified in ["A.swift::run", "P/A::run", "run"] {
        ty.qualified_name = qualified.into();
        assert_eq!(parent_path(&ty), None);
    }
    assert_eq!(module_identity_of(&ty).as_deref(), Some("P/Sources/Core"));
    assert_eq!(module_identity_of(&member), None);
    for (sig, expected) in [("@_exported import A", true), ("import A @_exported", false), ("", false)] {
        ty.signature = Some(sig.into());
        assert_eq!(is_exported_import(&ty), expected);
    }
}

#[test]
fn declaration_choice() {
    let mut r = call("run", Language::Swift);
    r.file_path = "pkg/src/A.swift".into();
    let score = |path: &str, depth, end| {
        let mut node = graph_node(path, path, Language::Swift);
        node.end_line = end;
        Scored { node, depth }
    };
    let mut pool = vec![];
    assert!(pick_declaration(&pool, &r).is_none());
    pool.extend([score("B.swift", 1, 1), score("C.swift", 1, 1)]);
    assert!(pick_declaration(&pool, &r).is_none());
    pool.push(score("pkg/D.swift", 1, 2));
    assert_eq!(pick_declaration(&pool, &r).unwrap().id, "pkg/D.swift");
    pool.extend([score(&r.file_path, 1, 1), score(&r.file_path, 1, 5)]);
    assert_eq!(pick_declaration(&pool, &r).unwrap().end_line, 5);
    pool.push(score("E.swift", 2, 1));
    assert_eq!(pick_declaration(&pool, &r).unwrap().id, "E.swift");
}
