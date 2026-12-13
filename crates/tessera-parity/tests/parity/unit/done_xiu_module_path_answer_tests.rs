use super::done_xiu_support::answers;
use crate::done::xiu::module_path_answer;

fn zut_module_path_answer() {
    for (case, answer, ok) in [
        ("module_path key", r#"{"module_path":"crate::shapes"}"#, true),
        ("another key", r#"{"file":"src/shapes.rs","path":"crate::shapes"}"#, true),
        ("the file echoed", r#"{"file":"src/shapes.rs"}"#, false),
        ("without crate::", r#"{"module_path":"shapes"}"#, false),
        ("a deeper path", r#"{"module_path":"crate::shapes::Circle"}"#, false),
        ("inside an array", r#"{"paths":["crate::shapes"]}"#, false),
    ] {
        let set = answers(&[], &[("c1", answer)], &[]);
        assert_eq!(module_path_answer(&set).is_ok(), ok, "{case}");
    }
}

case_table! {
    zut_module_path_answer,
}
