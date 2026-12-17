// codechi:test rit
use super::super::extract_script_block;
use super::add_options_members;
use ::kernel::ids::node_id;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn members_become_methods_owning_the_calls_written_in_them() {
    let content = "\nexport default {\n  methods: {\n    save() {\n      return getTokenMp();\n    }\n  },\n  setup() {\n    return getTokenMp();\n  }\n}\n";
    let units: Vec<u16> = content.encode_utf16().collect();
    let mut result = extract_script_block("Issue425Options.vue", &units, Language::Javascript);
    add_options_members(&units, 4, &mut result, "Issue425Options", "Issue425Options.vue", 1);
    let methods: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Method && n.language == Language::Vue).collect();
    let names: Vec<(&str, &str, u32, u32, u32)> =
        methods.iter().map(|n| (n.name.as_str(), n.qualified_name.as_str(), n.start_line, n.end_line, n.start_column)).collect();
    assert_eq!(names, [("save", "Issue425Options::save", 4, 7, 4), ("setup", "Issue425Options::setup", 8, 11, 2)]);
    assert_eq!(methods[0].id, node_id("Issue425Options.vue", "method", "Issue425Options.save", 8));
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let froms: Vec<&str> =
        result.unresolved_references.iter().filter(|r| r.reference_kind == calls).map(|r| r.from_node_id.as_str()).collect();
    assert_eq!(froms, [methods[0].id.as_str(), methods[1].id.as_str()]);
}

#[test]
fn a_script_without_an_options_object_is_left_as_it_is() {
    let units: Vec<u16> = "\nfunction go() {}\ngo();\n".encode_utf16().collect();
    let mut result = extract_script_block("A.vue", &units, Language::Javascript);
    let before = result.clone();
    add_options_members(&units, 0, &mut result, "A", "A.vue", 1);
    assert_eq!(result, before);
}
