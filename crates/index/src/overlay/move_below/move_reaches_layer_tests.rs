// codechi:test zut
use super::move_reach::MoveReach;
use super::move_reaches_layer::move_reaches_layer;
use ::shared::Language::{Go, Rust};

#[test]
fn distinguishes_a_revision_only_move_from_a_reachable_move() {
    type Row = (&'static str, fn(&mut MoveReach), bool);
    let cases: &[Row] = &[
        (
            "no moved paths",
            |r| {
                r.moved.clear();
                r.held_key_node_files.push(None);
            },
            false,
        ),
        ("all clear", |_| {}, false),
        ("held path", |r| r.layer_holds_a_moved_path = true, true),
        ("unknown key", |r| r.held_key_node_files.push(None), true),
        (
            "moved key",
            |r| r.held_key_node_files.push(Some("a".into())),
            true,
        ),
        (
            "unknown source",
            |r| r.override_source_files.push(None),
            true,
        ),
        (
            "moved source",
            |r| r.override_source_files.push(Some("a".into())),
            true,
        ),
        (
            "moved reference",
            |r| r.moved_references_in_reach = true,
            true,
        ),
        ("own name", |r| r.delta_names = ["own".into()].into(), true),
        (
            "reached name",
            |r| r.delta_names = ["below".into()].into(),
            true,
        ),
        ("configuration", |r| r.reference_languages = [Go].into(), true),
    ];
    for &(case, change, expected) in cases {
        let mut reach = MoveReach {
            moved: ["a".into()].into(),
            held_key_node_files: vec![Some("b".into())],
            override_source_files: vec![Some("c".into())],
            delta_names: ["other".into()].into(),
            layer_reference_names: ["own".into()].into(),
            reach_names: ["below".into()].into(),
            config_languages_moved: [Go].into(),
            reference_languages: [Rust].into(),
            ..MoveReach::default()
        };
        change(&mut reach);
        assert_eq!(move_reaches_layer(&reach), expected, "{case}");
    }
}
