use tool_orphans_fake::{FakeIo, FakeStore};
use project_fake::FakeProject;

#[test]
fn missing_symbol_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_inline_check::answer_inline_check(&project, &Default::default(), None, &FakeStore::default(), &FakeIo::default());
    let text = &answer.content[0].text;
    assert!(text.contains("symbol"), "{text}");
    assert!(!text.contains("Index:"));
}
