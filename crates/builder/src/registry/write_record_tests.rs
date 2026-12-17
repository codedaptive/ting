// codechi:test rit
//! Tests of `write_record`: real files in a temp dir.

use super::write_record::write_record;
use super::RegisteredProject;
use repo_state::git::temp_dir;

fn short() -> RegisteredProject {
    RegisteredProject {
        root: "/a".into(),
        common_dir: None,
        flags: 1,
        registered_at: "2001-02-03T04:05:06Z".into(),
        seed_nonce: None,
    }
}

const SHORT_TEXT: &str = "{\n  \"root\": \"/a\",\n  \"commonDir\": null,\n  \"flags\": 1,\n  \"registeredAt\": \"2001-02-03T04:05:06Z\"\n}\n";

mod integration {
    use super::*;

    #[test]
    fn zit_record_is_pretty_json_with_a_trailing_newline() {
        let dir = temp_dir("write-record-pretty");
        let file = dir.join("record.json");
        write_record(&file, &short()).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), SHORT_TEXT);
    }

    #[test]
    fn zit_no_temp_file_is_left_beside_the_record() {
        let dir = temp_dir("write-record-no-temp");
        write_record(&dir.join("record.json"), &short()).unwrap();
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["record.json"]);
    }

    #[test]
    fn zit_rewrite_replaces_the_whole_file() {
        let dir = temp_dir("write-record-rewrite");
        let file = dir.join("record.json");
        let long = RegisteredProject {
            root: "/a/much/longer/root/than/the/second/record".into(),
            common_dir: Some("/repo.git".into()),
            flags: 3,
            registered_at: "2001-02-03T04:05:06Z".into(),
            seed_nonce: Some("a-long-seed-nonce-value".into()),
        };
        write_record(&file, &long).unwrap();
        write_record(&file, &short()).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), SHORT_TEXT);
    }
}
