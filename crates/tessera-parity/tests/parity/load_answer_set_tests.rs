use crate::answer_key::AnswerKey;
use crate::load_answer_set::load_answer_set;
use crate::test_dir::TestDir;

fn reads_tool_folders_and_query_files() {
    let dir = TestDir::new("load-basic");
    dir.write("query/memory-store.txt", "enum CodexMemoryStore\n");
    dir.write("status/text.txt", "Files: 2\n");
    let set = load_answer_set(&dir.path).unwrap();
    assert_eq!(set.len(), 2);
    assert_eq!(
        set[&AnswerKey::new("query", "memory-store")],
        "enum CodexMemoryStore\n"
    );
    assert_eq!(set[&AnswerKey::new("status", "text")], "Files: 2\n");
}

fn a_nested_query_keeps_its_folder_in_the_query_name() {
    let dir = TestDir::new("load-nested");
    dir.write("scenarios/sync/after-edit.txt", "ok\n");
    let set = load_answer_set(&dir.path).unwrap();
    assert!(set.contains_key(&AnswerKey::new("scenarios", "sync/after-edit")));
}

fn files_that_are_not_answers_are_left_out() {
    let dir = TestDir::new("load-skip");
    dir.write("README.md", "about\n");
    dir.write("top-level.txt", "no tool folder\n");
    dir.write("query/notes.md", "not an answer\n");
    dir.write("query/a.txt", "x\n");
    let set = load_answer_set(&dir.path).unwrap();
    let keys: Vec<String> = set.keys().map(|k| k.to_string()).collect();
    assert_eq!(keys, ["query/a"]);
}

fn a_missing_folder_is_an_error() {
    let dir = TestDir::new("load-missing");
    assert!(load_answer_set(&dir.path.join("absent")).is_err());
}

case_table! {
    reads_tool_folders_and_query_files,
    a_nested_query_keeps_its_folder_in_the_query_name,
    files_that_are_not_answers_are_left_out,
    a_missing_folder_is_an_error,
}
