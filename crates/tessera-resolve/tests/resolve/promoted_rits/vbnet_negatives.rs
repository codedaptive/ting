//! Pinned fork 4fdda779 VB.NET no-edge assertions over real extract/index/resolve/store.
//! These protect against false project bindings; they do not claim the unported typed-receiver positive behavior.

use super::fixture::Indexed;
use ::shared_model::EdgeKind;

const RECEIVERS: &str = include_str!("fixtures/vbnet-receiver-types.json");
const INSTANCES: &str = include_str!("fixtures/vbnet-instance-member-refs.json");
const SCOPES: &str = include_str!("fixtures/vbnet-member-access-scope.json");

fn references_into(index: &Indexed, file: &str, name: &str) -> Vec<String> {
    let target = index.named(file, name);
    let mut sources: Vec<_> = index
        .store
        .edges_in(&target.id, &[EdgeKind::References])
        .unwrap()
        .into_iter()
        .map(|edge| {
            index
                .store
                .node_by_id(&edge.source)
                .unwrap()
                .unwrap()
                .qualified_name
        })
        .collect();
    sources.sort();
    sources
}

pub(crate) const CASES: &[crate::Case] = &[
    // vbnet-receiver-types.test.ts:406-410. The fixture includes the tempting Delete/Add methods.
    ("rit_vbnet_external_receiver_calls_do_not_bind_project_namesakes", || {
        let index = Indexed::from_json("rit-vb-external-receivers", RECEIVERS);
        for file in [
            "Download/Groups/DownloadGroupCollection.vb",
            "Hosts/DownloadableMediaHost.vb",
            "API/Base/UserDataBase.vb",
        ] {
            assert!(
                !index.store.nodes_by_file(file).unwrap().is_empty(),
                "{file} was indexed"
            );
            assert!(index.edges(file, EdgeKind::Calls).is_empty(), "{file}");
        }
        assert_eq!(index.named("API/UserDataBind.vb", "Add").name, "Add");
        assert_eq!(
            index
                .named("Download/Groups/DownloadGroup.vb", "Delete")
                .name,
            "Delete"
        );
    }),
    // vbnet-receiver-types.test.ts:412-414,421-423.
    ("rit_vbnet_builtin_and_outside_inherited_calls_do_not_bind_project_methods", || {
        let index = Indexed::from_json("rit-vb-outside-methods", RECEIVERS);
        assert_eq!(
            index.named("Plugin/UserData.vb", "CompareTo").name,
            "CompareTo"
        );
        assert_eq!(index.named("UI/Popup.vb", "Show").name, "Show");
        for file in ["Editors/UsersInfoForm.vb", "UI/MainForm.vb"] {
            assert!(index.edges(file, EdgeKind::Calls).is_empty(), "{file}");
        }
    }),
    // vbnet-instance-member-refs.test.ts:265-268.
    ("rit_vbnet_instance_member_reads_do_not_create_bare_type_references", || {
        let index = Indexed::from_json("rit-vb-no-bare-type-read", INSTANCES);
        for (file, name) in [("Holder.vb", "Holder"), ("Node.vb", "Node")] {
            assert!(references_into(&index, file, name).is_empty(), "{name}");
        }
    }),
    // vbnet-instance-member-refs.test.ts:332-337.
    ("rit_vbnet_outside_object_untyped_and_indexed_values_do_not_reference_namesake_members", || {
        let index = Indexed::from_json("rit-vb-instance-namesakes", INSTANCES);
        for member in ["Length", "Count", "Value"] {
            assert!(
                references_into(&index, "Lookalike.vb", member).is_empty(),
                "{member}"
            );
        }
        assert!(!references_into(&index, "Holder.vb", "SharedCache")
            .contains(&"Negatives::Shadowed".to_string()));
    }),
    // vbnet-member-access-scope.test.ts:405-409.
    ("rit_vbnet_namespace_reads_do_not_cross_into_another_project", || {
        let index = Indexed::from_json("rit-vb-project-read-negative", SCOPES);
        assert_eq!(
            index.named("Plugin/Report.vb", "Run").qualified_name,
            "Report::Run"
        );
        for name in ["MaxLines", "Invoice"] {
            assert!(!references_into(&index, "Billing/Invoice.vb", name)
                .contains(&"Report::Run".to_string()));
        }
    }),
    // vbnet-member-access-scope.test.ts:428-429,437,444.
    ("rit_vbnet_shadowed_and_external_names_do_not_create_spurious_member_reads", || {
        let index = Indexed::from_json("rit-vb-shadowed-reads", SCOPES);
        for (file, name) in [
            ("Model.vb", "Widget"),
            ("Model.vb", "Length"),
            ("Scopes.vb", "Mode"),
            ("Client.vb", "Responser"),
        ] {
            assert!(
                references_into(&index, file, name).is_empty(),
                "{file}:{name}"
            );
        }
    }),
    // vbnet-member-access-scope.test.ts:455-456,458.
    ("rit_vbnet_imported_name_reads_do_not_reach_the_other_namespace_or_project", || {
        let index = Indexed::from_json("rit-vb-namespace-namesakes", SCOPES);
        for (file, name) in [
            ("Twitter/UserData.vb", "ChannelsLabel"),
            ("Plugin/UserData.vb", "ChannelsLabel"),
            ("Lib/Helper.vb", "Name"),
        ] {
            assert!(
                references_into(&index, file, name).is_empty(),
                "{file}:{name}"
            );
        }
    }),
    // vbnet-member-access-scope.test.ts:461-466.
    ("rit_vbnet_same_named_fields_on_other_forms_are_not_read", || {
        let index = Indexed::from_json("rit-vb-other-form-reads", SCOPES);
        assert!(
            !references_into(&index, "Forms/MainForm.Designer.vb", "Button1")
                .contains(&"OtherForm::Reload".to_string())
        );
        assert!(
            !references_into(&index, "Forms/OtherForm.Designer.vb", "Button1")
                .contains(&"MainForm::Button1_Click".to_string())
        );
        assert!(references_into(&index, "Model.vb", "Length").is_empty());
    }),
];
