use tool_orphans_fake::{FakeIo, FakeStore};
use project_fake::FakeProject;

#[test]
fn missing_symbols_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_orphaned_by::answer_orphaned_by(&project, &Default::default(), None, &FakeStore::default(), &FakeIo::default());
    let text = &answer.content[0].text;
    assert!(text.contains("symbols"), "{text}");
    assert!(!text.contains("Index:"));
}
