// codechi:test rit
use super::super::explore_render_fixture_tests::sym;
use super::*;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::prove_emitted_ranges;
use crate::explore::source::SourceView;
#[test]
fn full_spans_keep_cr_and_indentation_while_nested_definitions_do_not_duplicate_source() {
    let text = "  alpha() {\r\n    inner();\r\n    inner();\r\n  }\r\n  beta() {\r";
    let view = SourceView::new(text, true);
    let alpha = sym("alpha", 1, 4);
    let nested = sym("inner", 2, 3);
    let beta = sym("beta", 5, 5);
    let mut bodies = AdaptiveBodies::default();
    bodies.ids.insert("alpha".into());
    let out = emit_adaptive_source("a.ts", &view, &[&alpha, &nested, &beta], &bodies, 12, true);
    assert_eq!(out.parts.len(), 2);
    assert!(out.focused);
    assert_eq!(
        out.parts[0],
        view.render(ExploreLineRange { start: 1, end: 4 }).unwrap()
    );
    assert_eq!(out.parts[1].text, "5\tbeta() {");
    assert_eq!(
        prove_emitted_ranges(&view, &out.parts),
        [ExploreLineRange { start: 1, end: 4 }]
    );
}
#[test]
fn window_notes_preserve_exact_prefix_proof_and_the_whole_host_still_covers_nested_symbols() {
    let text = "  body();\r\n".repeat(100);
    let view = SourceView::new(&text, true);
    let alpha = sym("alpha", 1, 100);
    let nested = sym("nested", 10, 11);
    let spans = vec![
        ExploreLineRange { start: 1, end: 5 },
        ExploreLineRange { start: 50, end: 55 },
    ];
    let mut bodies = AdaptiveBodies::default();
    bodies.windows.insert("alpha".into(), spans.clone());
    let out = emit_adaptive_source("a.ts", &view, &[&alpha, &nested], &bodies, 12, true);
    assert_eq!(out.parts.len(), 2);
    assert!(out.parts[0].text.contains("lines 6-49"));
    assert!(out.parts[1].text.contains("lines 56-100"));
    assert_eq!(prove_emitted_ranges(&view, &out.parts), spans);
}
