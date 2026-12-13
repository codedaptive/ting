//! Supported resolved-edge assertions from fork 4fdda779 vbnet-*.test.ts, through real extraction/index/resolve/store.
//! Fixtures retain the fork's source text, except the shared-member-refs Weird.vb CRLF fixture, which is omitted, so
//! its assertions (vbnet-shared-member-refs.test.ts:178,185,187) are not asserted here. Each test asserts only the
//! fork assertions its comment cites.

use super::fixture::Indexed;
use ::shared_model::EdgeKind;

const BODIES: &str = include_str!("fixtures/vbnet-member-bodies.json");
const BARE: &str = include_str!("fixtures/vbnet-bare-member-scope.json");
const ACCESS: &str = include_str!("fixtures/vbnet-member-access.json");
const KEYWORDS: &str = include_str!("fixtures/vbnet-keyword-prefixed-names.json");
const SHARED: &str = include_str!("fixtures/vbnet-shared-member-refs.json");
const TIES: &str = include_str!("fixtures/vbnet-project-ties.json");
const STDLIB: &str = include_str!("fixtures/vbnet-std-methods.json");

fn targets(index: &Indexed, file: &str, from: &str, kind: EdgeKind) -> Vec<String> {
    let mut found: Vec<_> = index
        .outgoing(file, from, kind)
        .into_iter()
        .map(|(_, n)| n.qualified_name)
        .collect();
    found.sort();
    found
}

pub(crate) const CASES: &[crate::Case] = &[
    // vbnet-member-bodies.test.ts:171.
    ("rit_vbnet_structure_constructor_resolves_its_helper_call", || {
        let index = Indexed::from_json("rit-vb-structure", BODIES);
        assert_eq!(
            targets(&index, "UserMedia.vb", "New", EdgeKind::Calls),
            ["Helper::Log"]
        );
    }),
    // vbnet-member-bodies.test.ts:174-177.
    ("rit_vbnet_property_accessors_resolve_calls_from_the_property", || {
        let index = Indexed::from_json("rit-vb-accessors", BODIES);
        assert_eq!(
            targets(&index, "Box.vb", "Value", EdgeKind::Calls),
            ["Helper::Compute", "Helper::Store"]
        );
        assert_eq!(
            targets(&index, "UserMedia.vb", "Name", EdgeKind::Calls),
            ["Helper::Format"]
        );
    }),
    // vbnet-member-bodies.test.ts:179-182.
    ("rit_vbnet_property_initializers_resolve_calls_and_instantiations", || {
        let index = Indexed::from_json("rit-vb-property-init", BODIES);
        assert_eq!(
            targets(&index, "Box.vb", "Auto", EdgeKind::Calls),
            ["Helper::Seed"]
        );
        assert_eq!(
            targets(&index, "Box.vb", "Lst", EdgeKind::Instantiates),
            ["Widget"]
        );
    }),
    // vbnet-member-bodies.test.ts:184-188.
    ("rit_vbnet_field_initializers_resolve_each_declarators_calls_and_instantiations", || {
        let index = Indexed::from_json("rit-vb-field-init", BODIES);
        assert_eq!(
            targets(&index, "Box.vb", "Def", EdgeKind::Calls),
            ["Helper::Compute"]
        );
        assert_eq!(
            targets(&index, "Box.vb", "Other", EdgeKind::Calls),
            ["Helper::Seed"]
        );
        assert_eq!(
            targets(&index, "Box.vb", "_items", EdgeKind::Instantiates),
            ["Widget"]
        );
        assert_eq!(
            targets(&index, "Box.vb", "_helper", EdgeKind::Instantiates),
            ["Helper"]
        );
    }),
    // vbnet-member-bodies.test.ts:191-198.
    ("rit_vbnet_custom_event_resolves_its_handler_without_giving_member_edges_to_the_class", || {
        let index = Indexed::from_json("rit-vb-event", BODIES);
        assert_eq!(
            targets(&index, "Box.vb", "Changed", EdgeKind::Calls),
            ["Helper::Attach"]
        );
        assert!(targets(&index, "Box.vb", "Box", EdgeKind::Calls).is_empty());
        assert!(targets(&index, "Box.vb", "Box", EdgeKind::Instantiates).is_empty());
    }),
    // vbnet-bare-member-scope.test.ts:87-93, the Logger::Log target only; the inherited UserDataBase targets (:89-90)
    // are not asserted here.
    ("rit_vbnet_bare_call_resolves_the_unique_module_method", || {
        let index = Indexed::from_json("rit-vb-bare-module", BARE);
        assert!(targets(
            &index,
            "API/Instagram/UserData.vb",
            "SetTagsLimit",
            EdgeKind::Calls
        )
        .contains(&"Logger::Log".to_string()));
    }),
    // vbnet-bare-member-scope.test.ts:95-99.
    ("rit_vbnet_nested_class_bare_call_resolves_the_unique_enclosing_method", || {
        let index = Indexed::from_json("rit-vb-nested-bare", BARE);
        assert_eq!(
            targets(&index, "API/Instagram/UserData.vb", "Tick", EdgeKind::Calls),
            ["API.Instagram::UserData::Report"]
        );
    }),
    // vbnet-member-access.test.ts:107-109. Its unresolved-receiver Add/Size negatives (:105-106) are not asserted here.
    ("rit_vbnet_member_access_keeps_supported_module_and_unique_bare_calls", || {
        let index = Indexed::from_json("rit-vb-member-access", ACCESS);
        let calls = targets(
            &index,
            "MainForm.vb",
            "InitializeComponent",
            EdgeKind::Calls,
        );
        for expected in ["Logger::Log", "Notifier::Notify", "MainForm::Refresh"] {
            assert!(
                calls.iter().any(|name| name == expected),
                "missing {expected}: {calls:?}"
            );
        }
    }),
    // vbnet-member-access.test.ts:120. The negative AppsForm assertion at :119 is not asserted here.
    ("rit_vbnet_nested_point_constructor_resolves_the_project_type", || {
        let index = Indexed::from_json("rit-vb-nested-point", ACCESS);
        assert_eq!(
            targets(&index, "UI/ButtonEx.vb", "Draw", EdgeKind::Instantiates),
            ["ButtonEx::SymbolDrawer::Point"]
        );
    }),
    // vbnet-keyword-prefixed-names.test.ts:238,240. The typed-local NewItem call at :239 is not asserted here.
    ("rit_vbnet_keyword_prefixed_static_and_module_methods_resolve", || {
        let index = Indexed::from_json("rit-vb-keyword-methods", KEYWORDS);
        let calls = targets(&index, "User.vb", "Run", EdgeKind::Calls);
        for expected in ["Constants::Reload", "Holder::SharedHelper"] {
            assert!(
                calls.contains(&expected.to_string()),
                "missing {expected}: {calls:?}"
            );
        }
    }),
    // vbnet-shared-member-refs.test.ts:190-191, supported parenthesized call from Consumer::Run.
    ("rit_vbnet_shared_method_call_keeps_its_calls_edge", || {
        let index = Indexed::from_json("rit-vb-shared-call", SHARED);
        assert_eq!(
            targets(&index, "Consumer.vb", "Run", EdgeKind::Calls),
            ["AppSession::GetGreeting"]
        );
    }),
    // vbnet-shared-member-refs.test.ts:192-193.
    ("rit_vbnet_address_of_shared_method_is_a_reference_not_a_call", || {
        let index = Indexed::from_json("rit-vb-address-of", SHARED);
        let references = targets(&index, "Form1.vb", "Setup", EdgeKind::References);
        assert_eq!(
            references
                .iter()
                .filter(|name| name.as_str() == "AppSession::OnTick")
                .count(),
            1
        );
        assert!(!targets(&index, "Form1.vb", "Setup", EdgeKind::Calls)
            .contains(&"AppSession::OnTick".to_string()));
    }),
    // vbnet-std-methods.test.ts:68-70. The owner-word receiver case at :72-74 is not asserted here.
    ("rit_vbnet_standard_method_on_an_untyped_receiver_does_not_bind_a_project_namesake", || {
        let index = Indexed::from_json("rit-vb-standard-method", STDLIB);
        assert_eq!(
            index
                .named("Video/VideoScript.vb", "Contains")
                .qualified_name,
            "VideoScript::Contains"
        );
        assert!(targets(
            &index,
            "Audio/AudioProfile.vb",
            "IsInputSupported",
            EdgeKind::Calls
        )
        .is_empty());
    }),
    // vbnet-project-ties.test.ts:136-138.
    ("rit_vbnet_untyped_receiver_does_not_guess_between_duplicate_project_methods", || {
        let index = Indexed::from_json("rit-vb-ambiguous-method", TIES);
        assert!(index.edges("App/Main.vb", EdgeKind::Calls).is_empty());
    }),
];
