// codechi:test rit
use super::detect_swiftui::detect_swiftui;
use ::resolve_base::context::MemoryContext;

#[test]
fn import_and_literal_project_extensions_detect_without_guessing_other_paths() {
    for (file, text, expected) in [
        ("Home.swift", "import SwiftUI", true),
        ("Home.m", "import SwiftUI", false),
        ("App.xcodeproj", "", true),
        ("App.xcworkspace", "", true),
        ("App.xcodeproj/project.pbxproj", "", false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, text);
        assert_eq!(detect_swiftui(&ctx), expected, "{file}");
    }
}
