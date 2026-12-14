use std::path::Path;

use ::project_roots::server_data_folder;

use project_roots::call_data_folder;

#[test]
fn call_data_folder_is_the_clis_folder_only_on_a_cli_call() {
    assert_eq!(server_data_folder(), std::env::var("CCTING_DIR").ok());
    let root = Path::new("/project");
    // Without a CLI root the contract is "the server's own choice", so that row is compared with the server's folder.
    let rows: [(&str, Option<&Path>, Option<&str>, Option<String>); 3] = [
        ("cli root, named folder", Some(root), Some("x"), Some("x".to_string())),
        ("cli root, folder unset", Some(root), None, None),
        ("no cli root, named folder", None, Some("x"), server_data_folder()),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(row, cli_root, folder, expected)| {
            let actual = call_data_folder(cli_root, folder);
            (actual != expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
