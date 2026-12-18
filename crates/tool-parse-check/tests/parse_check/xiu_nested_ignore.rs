// codechi:test rit
use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use serde_json::{json, Value};

use crate::xiu_c_fixture::{json_answer, Repo};

fn check_nested_ignore(pattern: &str, file: &str, not_indexed: bool) {
    let repo = Repo::new();
    std::fs::create_dir_all(repo.dir.path.join("pkg")).unwrap();
    std::fs::write(repo.dir.path.join("pkg/.gitignore"), pattern).unwrap();
    let args = json!({"file": file});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], file, "{result}");
    assert_eq!(result.get("hash"), Some(&Value::Null), "{result}");
    assert_eq!(result["stale"], false, "{result}");
    assert_eq!(result["imports"], json!([]), "{result}");
    assert!(result["indexState"].is_array(), "{result}");
    assert!(result.get("files").is_none(), "{result}");
    if not_indexed {
        assert_eq!(result["not_indexed"], ::tool_support::handlers::xiu::NOT_INDEXED, "{result}");
    } else {
        assert!(result.get("not_indexed").is_none(), "{result}");
    }
}

macro_rules! rows {
    ($(($name:ident, $pattern:expr, $file:expr, $not_indexed:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_nested_ignore($pattern, $file, $not_indexed);
            }
        )+
    };
}

rows!(
    (zit_xiu_nested_ignore_ignored, "gen/\n", "pkg/gen/never.rs", true),
    (zit_xiu_nested_ignore_file_pattern, "*.py\n", "pkg/sub/never.py", true),
    (zit_xiu_nested_ignore_not_ignored, "gen/\n", "pkg/src/never.rs", false),
    (zit_xiu_nested_ignore_relative_to_folder, "/gen/\n", "gen/never.rs", false),
);
