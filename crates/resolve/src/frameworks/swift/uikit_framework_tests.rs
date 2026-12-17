// codechi:test zit
use super::UikitFramework;
use crate::frameworks::FrameworkResolver;

#[test]
fn uikit_does_not_duplicate_kernel_controller_or_view_nodes() {
    let found = UikitFramework.extract(
        "App.swift",
        "import UIKit\nclass Home: UIViewController {}\nclass Card: UIView {}\n",
    );
    assert!(found.nodes.is_empty());
    assert!(found.references.is_empty());
}
