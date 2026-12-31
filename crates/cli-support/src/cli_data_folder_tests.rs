// codechi:test zut
use super::cli_data_folder;

#[test]
fn zut_cli_data_folder_is_the_raw_ccting_dir() {
    // (CCTING_DIR, folder named)
    let rows: [(Option<&str>, Option<&str>); 3] = [(Some(".custom"), Some(".custom")), (Some(""), Some("")), (None, None)];
    for (value, expected) in rows {
        let env = |name: &str| (name == "CCTING_DIR").then_some(value).flatten().map(String::from);
        assert_eq!(cli_data_folder(&env).as_deref(), expected, "{value:?}");
    }
}
