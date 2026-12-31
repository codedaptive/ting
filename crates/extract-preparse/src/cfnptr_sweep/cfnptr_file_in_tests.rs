// codechi:test zit
use super::{CfnptrFileIn, CfnptrStructIn};

#[test]
fn carries_raw_text_and_struct_extents() {
    let file = CfnptrFileIn {
        text: "struct s { int a; };\r\n".into(),
        structs: vec![CfnptrStructIn { id: "struct:s".into(), start_line: 1, end_line: 1 }],
    };
    assert_eq!(file.clone(), file);
    assert!(file.text.ends_with("\r\n"), "text is kept raw, line endings included");
}
