// codechi:test rit
use super::detect_uikit::detect_uikit;
use ::resolve_base::context::MemoryContext;

#[test]
fn swift_uiview_mentions_suffice_but_other_file_extensions_do_not() {
    for (file, text, expected) in [
        ("View.swift", "class Card: UIView {}", true),
        ("VC.swift", "class Home: UIViewController {}", true),
        ("App.swift", "import UIKit", true),
        ("Other.m", "import UIKit", false),
        ("App.swift", "import SwiftUI", false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, text);
        assert_eq!(detect_uikit(&ctx), expected);
    }
}
