// codechi:test rit
use super::explore_render_fixture_tests::section;
use super::*;
#[test]
fn pointer_and_complete_source_fence_are_independent() {
    let mut s = section();
    assert!(!section_text(&s).contains("```"));
    s.body = "1\t  a();\r".into();
    let text = section_text(&s);
    assert!(text.contains("already served"));
    assert!(text.contains("```typescript\n1\t  a();\r\n```"));
}
