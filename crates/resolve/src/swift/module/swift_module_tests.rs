// codechi:test zit
//! A file's SwiftPM module.

use super::{swift_module, ModuleOf};

fn module(id: &str, name: &str) -> Option<ModuleOf> {
    Some(ModuleOf {
        id: id.into(),
        name: name.into(),
    })
}

#[test]
fn sources_and_tests_targets() {
    assert_eq!(swift_module("Sources/Core/A.swift"), module("Core", "Core"));
    assert_eq!(
        swift_module("Tests/CoreTests/B.swift"),
        module("CoreTests", "CoreTests")
    );
    assert_eq!(
        swift_module("Sources/mcp-tool/Deep/C.swift"),
        module("mcp-tool", "mcp_tool")
    );
}

#[test]
fn a_file_directly_under_sources_or_another_layout_has_none() {
    assert_eq!(swift_module("Sources/A.swift"), None);
    assert_eq!(swift_module("App/Models/Account.swift"), None);
    assert_eq!(swift_module("A.swift"), None);
}

#[test]
fn the_last_sources_wins() {
    assert_eq!(
        swift_module("Packages/P/Sources/Core/Sources/Inner/A.swift"),
        module("Inner", "Inner")
    );
}
