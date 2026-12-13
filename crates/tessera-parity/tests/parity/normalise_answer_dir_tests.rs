use crate::normalise_answer_dir::normalise_answer_dir;
use crate::test_dir::TestDir;

fn writes_every_raw_answer_normalised_under_the_same_path() {
    let raw = TestDir::new("nad-raw");
    let out = TestDir::new("nad-out");
    raw.write("status/text.txt", "Project: /w/repo\n  DB Size: 1 MB\n");
    raw.write("scenarios/sync/edit.txt", "in 2s\n");
    let subs = vec![("/w/repo".to_string(), "<ROOT>".to_string())];
    let written = normalise_answer_dir(&raw.path, &out.path, &subs).unwrap();
    assert_eq!(written, 2);
    assert_eq!(
        out.read("status/text.txt"),
        "Project: <ROOT>\n  DB Size: <SIZE>\n"
    );
    assert_eq!(out.read("scenarios/sync/edit.txt"), "in <DUR>\n");
}

fn a_stale_answer_in_the_output_is_removed_and_other_files_stay() {
    let raw = TestDir::new("nad-raw2");
    let out = TestDir::new("nad-out2");
    raw.write("query/a.txt", "a\n");
    out.write("query/old.txt", "gone\n");
    out.write("README.md", "kept\n");
    normalise_answer_dir(&raw.path, &out.path, &[]).unwrap();
    assert!(!out.path.join("query/old.txt").exists());
    assert_eq!(out.read("README.md"), "kept\n");
    assert_eq!(out.read("query/a.txt"), "a\n");
}

fn a_missing_raw_folder_is_an_error() {
    let out = TestDir::new("nad-out3");
    assert!(normalise_answer_dir(&out.path.join("absent"), &out.path, &[]).is_err());
}

case_table! {
    writes_every_raw_answer_normalised_under_the_same_path,
    a_stale_answer_in_the_output_is_removed_and_other_files_stay,
    a_missing_raw_folder_is_an_error,
}
