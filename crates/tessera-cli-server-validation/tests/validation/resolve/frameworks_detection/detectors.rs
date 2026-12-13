use super::*;

/// Line `line` (1-based) of a file at the pin.
fn line_of(ctx: &PinContext, path: &str, line: usize) -> String {
    let text = ctx
        .blob(path)
        .unwrap_or_else(|| panic!("{path} is not a file at the pin"));
    text.lines()
        .nth(line - 1)
        .unwrap_or_else(|| panic!("{path} has fewer than {line} lines"))
        .to_string()
}

fn default_detected(ctx: &PinContext) -> Vec<String> {
    FrameworkRegistry::default()
        .detect(ctx)
        .iter()
        .map(|f| f.name().to_string())
        .collect()
}

fn the_default_detectors_on_the_pin_name_swiftui_then_uikit() {
    let ctx = PinContext::open();
    assert_eq!(default_detected(&ctx), ["swiftui", "uikit"]);
}

fn import_witnesses() {
    crate::cases::table(&[
        ("SwiftUI", ("apps/Mootx01-Setup/Sources/Mootx01Setup/Mootx01SetupApp.swift", 7)),
        ("UIKit", ("apps/Mootx01-App/ShareExtension/ShareViewController.swift", 5)),
    ], |name, &(path, line)| {
        assert_eq!(line_of(&PinContext::open(), path, line).trim(), format!("import {name}"));
    });
}

fn absent_frameworks() {
    // The pin has no root Cargo manifest and no Objective-C implementation.
    crate::cases::table(&[("rust", ()), ("vapor", ()), ("swift-objc-bridge", ())], |name, _| {
        let detector = FrameworkRegistry::default().get(name).expect("registered resolver");
        assert_eq!(detector.detect(&PinContext::open()), Ok(false));
    });
}

#[test]
#[ignore = "requires the pinned PARITY_WORK/corpus from prepare-corpus.sh"]
fn frameworks_at_the_parity_pin() {
    check_cases![the_default_detectors_on_the_pin_name_swiftui_then_uikit, import_witnesses, absent_frameworks];
}
