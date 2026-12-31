// codechi:test zut
use super::nearest_file;

#[test]
fn zut_nearest_file() {
    let rows: [(&[&str], &str, Option<&str>); 4] = [
        (&[], "a/y.pas", None),
        (&["a/x.pas"], "b/y.pas", Some("a/x.pas")),
        (&["a/b/x.pas", "a/c/x.pas"], "a/c/y.pas", Some("a/c/x.pas")),
        (&["p/x.pas", "q/x.pas"], "r/y.pas", Some("p/x.pas")),
    ];
    for (files, from, expected) in rows {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        assert_eq!(nearest_file(&files, from).as_deref(), expected, "{files:?} from {from}");
    }
}
