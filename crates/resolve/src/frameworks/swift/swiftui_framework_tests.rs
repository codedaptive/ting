// codechi:test zit
use super::SwiftuiFramework;
use crate::frameworks::FrameworkResolver;

#[test]
fn swiftui_does_not_duplicate_kernel_view_or_app_nodes() {
    let found = SwiftuiFramework.extract(
        "App.swift",
        "import SwiftUI\n@main struct Demo: App {}\nstruct HomeView: View {}\n",
    );
    assert!(found.nodes.is_empty());
    assert!(found.references.is_empty());
}
