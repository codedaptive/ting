// codechi:test zut
use super::*;
#[test]
fn suffixes_distinguish_same_named_files_and_suffix_paths() {
    let p = [
        "src/common/a.ts".into(),
        "src/node/a.ts".into(),
        "a/b.ts".into(),
        "x/a/b.ts".into(),
    ];
    let labels = shortest_unique_suffixes(&p);
    assert_eq!(labels[&p[0]], "common/a.ts");
    assert_eq!(labels[&p[1]], "node/a.ts");
    assert_eq!(labels[&p[2]], "a/b.ts");
    assert_eq!(labels[&p[3]], "x/a/b.ts");
}
