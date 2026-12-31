// codechi:test rit
//! Sibling tests of `detect_swift_objc` (fork `detect`, swift-objc.ts 258–268; swift-objc-bridge-resolver.test.ts
//! 63–82): an indexed `.swift` file and an indexed `.m` or `.mm` file together, and nothing less.

use super::detect_swift_objc::detect_swift_objc;
use ::resolve_base::context::MemoryContext;

fn detected(indexed: &[&str]) -> bool {
    let mut ctx = MemoryContext::default();
    for file in indexed {
        ctx.add_file(file, "");
    }
    detect_swift_objc(&ctx)
}

#[test]
fn swift_with_an_objc_implementation_is_detected() {
    assert!(detected(&["A.swift", "B.m"]));
}

#[test]
fn swift_with_an_objc_plus_plus_implementation_is_detected() {
    assert!(detected(&["A.swift", "B.mm"]));
}

#[test]
fn either_language_alone_is_not_detected() {
    assert!(!detected(&["A.swift"]));
    assert!(!detected(&["B.m"]));
    assert!(!detected(&["B.mm"]));
    assert!(!detected(&[]));
}

#[test]
fn an_objc_header_is_not_an_objc_implementation() {
    // swift-objc.ts 264 counts only `.m` and `.mm`.
    assert!(!detected(&["A.swift", "B.h"]));
}

#[test]
fn a_file_on_disk_that_the_index_does_not_hold_is_not_counted() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "");
    ctx.add_disk_file("B.m", "");
    assert!(!detect_swift_objc(&ctx));
}
