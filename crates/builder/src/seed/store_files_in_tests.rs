// codechi:test zit
mod integration {
    use std::fs;

    use ::repo_state::git::temp_dir;
    use super::super::store_files_in::store_files_in;

    macro_rules! store_file_case {
        ($name:ident, $filename:expr, $directory:expr, $bytes:expr, $listed:expr) => {
            mod $name {
                use super::*;

                #[test]
                fn store_files_in_lists_store_files_by_name() {
                    let folder = temp_dir(&format!("store-files-in-{}", stringify!($name)));
                    let path = folder.join($filename);
                    if $directory {
                        fs::create_dir(&path).unwrap();
                    } else {
                        fs::write(&path, vec![b'x'; $bytes]).unwrap();
                    }
                    let other = folder.join("ccting-own-3.db");
                    fs::write(&other, vec![b'x'; 100]).unwrap();
                    let expected = if $listed { vec![other, path] } else { vec![other] };
                    assert_eq!(store_files_in(&folder).unwrap(), expected);
                }
            }
        };
    }
    store_file_case!(empty, "ccting.db", false, 0, true);
    store_file_case!(nonempty, "ccting.db", false, 100, true);
    store_file_case!(directory, "ccting.db", true, 0, false);
    store_file_case!(non_store, "notes.txt", false, 100, false);
}
