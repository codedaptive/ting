// codechi:test rit
mod support;

use extract_cfml::cfml::{extract_cfml, is_bare_script_cfml};
use shared::{Language, NodeKind};
use support::node;

#[test]
fn zit_bare_script_component_methods_are_scoped_to_filename() {
    let result = extract_cfml("svc/UserService.cfc", "component {\n  function save(any u) { return u; }\n}\n", Language::Cfml);
    node(&result, NodeKind::Method, "save", "UserService::save");
}

#[test]
fn zit_tag_component_method_is_scoped_to_filename() {
    let result = extract_cfml("tag/TagService.cfc", "<cfcomponent>\n<cffunction name=\"save\"><cfreturn 1></cffunction>\n</cfcomponent>\n", Language::Cfml);
    node(&result, NodeKind::Method, "save", "TagService::save");
}

#[test]
fn zit_component_script_block_method_is_scoped_to_filename() {
    let result = extract_cfml("mod/ModuleConfig.cfc", "<cfcomponent>\n<cfscript>\nfunction configure() { return 1; }\n</cfscript>\n</cfcomponent>\n", Language::Cfml);
    node(&result, NodeKind::Method, "configure", "ModuleConfig::configure");
}

#[test]
fn zit_bare_script_detection_skips_bom_whitespace_and_comments() {
    for (source, expected) in [
        ("\u{feff} \n// heading\n/* block */ component {}", true),
        ("\u{feff} \n// heading\n/* block */ <cfcomponent></cfcomponent>", false),
        ("component {}", true),
        ("<cfcomponent></cfcomponent>", false),
    ] {
        assert_eq!(is_bare_script_cfml(source), expected, "{source:?}");
    }
}

#[test]
fn zit_script_cfc_and_cfs_stamp_nodes_and_references_with_requested_language() {
    let source = "component {\n function save() { helper(); }\n}\n";
    for (path, language) in [("UserService.cfc", Language::Cfml), ("UserService.cfs", Language::Cfscript)] {
        let result = extract_cfml(path, source, language);
        node(&result, NodeKind::Method, "save", "UserService::save");
        assert!(result.unresolved_references.iter().any(|r| r.reference_name == "helper"));
        assert!(result.nodes.iter().all(|n| n.language == language));
        assert!(result.unresolved_references.iter().all(|r| r.language == Some(language)));
    }
}
