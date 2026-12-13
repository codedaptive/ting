use cli_index_notices::init_data_dir_notice;
use ::store::location::DEFAULT_INDEX_DIR;
use std::path::Path;

#[test]
fn only_a_different_owner_selected_directory_explains_the_wsl_choice() {
    for name in [".ccting", ".custom"] {
        assert_eq!(init_data_dir_notice(&Path::new("/project").join(name), name), None);
    }
    assert_eq!(init_data_dir_notice(Path::new("/project/.ccting-wsl"), ".ccting").unwrap(),
        format!("The index is in .ccting-wsl/: this project is on a Windows drive, so WSL keeps its own index \
         rather than share {DEFAULT_INDEX_DIR}/ with Ting on Windows. Set CCTING_DIR to choose the name yourself."));
}
